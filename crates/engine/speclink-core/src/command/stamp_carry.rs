//! The `stamp-carry` command (remote-stale-stamp-guard D5): the write half of
//! `speclink review carry` for a caller whose documents live elsewhere.
//!
//! A checkout reads the stamps, compares the files with git, and sends what it
//! found. Time passes in between, so the command runs [`station::carry_gate`]
//! again and takes the verdicts only when they are about the stamps and the
//! open tickets as they are now. The write itself is [`station::carry`]'s, the
//! one the local command uses.
//!
//! The fingerprints are the caller's word: nothing here can read the code. It
//! is the same trust as a stamp that arrives with its scope
//! ([`station::stamp_with_scope`]).

use super::{classify, CommandError, CommandOutcome, InvalidContent, Refusal};
use crate::model::checked_commit;
use crate::station::{self, CarryFile, CarryState, CarryStation, CarryStatus, CarryVerdicts, StationId};
use crate::store::Store;
use anyhow::{bail, Result};
use std::collections::BTreeMap;

/// What a checkout found for every file of one station.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StampVerdicts {
    pub station: StationId,
    /// The rounds of the station's open ticket when the checkout read it;
    /// `None` when it had none. A ticket opened or continued since then is
    /// somebody's work that these verdicts do not know, and a carry would
    /// consume it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_rounds: Option<u64>,
    pub files: Vec<CarryFile>,
}

/// `stamp-carry` outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StampCarryOutcome {
    pub change: String,
    pub state: CarryState,
    /// The commit the carried stamps record.
    pub commit: String,
    /// The stations whose stamp was updated, `review` before `verify`; empty
    /// when nothing was written.
    pub stations: Vec<StationId>,
}

pub(super) fn run(
    store: &dyn Store,
    change: String,
    head_commit: &str,
    judged: &[StampVerdicts],
) -> std::result::Result<CommandOutcome, CommandError> {
    carry(store, change, head_commit, judged).map(CommandOutcome::StampCarry).map_err(classify)
}

fn carry(store: &dyn Store, change: String, head_commit: &str, judged: &[StampVerdicts]) -> Result<StampCarryOutcome> {
    let gate = station::carry_gate(store, &change)?;
    let commit = checked_commit(head_commit)?;
    let judged = by_station(judged)?;
    let verdicts = match_to_current_stamps(&change, &gate.stations, &judged)?;
    let state = station::carry(store, &gate, &verdicts, &commit)?;
    let carried = state == CarryState::Carried;
    let stations = gate.stations.iter().filter(|_| carried).map(|s| s.station.id).collect();
    Ok(StampCarryOutcome { change, state, commit, stations })
}

/// One station's verdicts, its files by path.
struct Judged<'a> {
    ticket_rounds: Option<u64>,
    files: BTreeMap<&'a str, &'a CarryFile>,
}

/// The request by station and path. What is wrong whatever the stamps say —
/// a station or a path given twice, a value that is no fingerprint, a verdict
/// its own fingerprints deny — is the caller's error.
fn by_station(judged: &[StampVerdicts]) -> Result<BTreeMap<StationId, Judged<'_>>> {
    let mut stations = BTreeMap::new();
    for StampVerdicts { station, ticket_rounds, files } in judged {
        let noun = station.station().noun;
        let mut by_path = BTreeMap::new();
        for file in files {
            check_verdict(noun, file)?;
            if by_path.insert(file.path.as_str(), file).is_some() {
                bail!(InvalidContent(format!("the {noun} station judges '{}' more than once", file.path)));
            }
        }
        if stations.insert(*station, Judged { ticket_rounds: *ticket_rounds, files: by_path }).is_some() {
            bail!(InvalidContent(format!("the {noun} station is in the request more than once")));
        }
    }
    Ok(stations)
}

fn check_verdict(noun: &str, file: &CarryFile) -> Result<()> {
    let CarryFile { path, status, hash, recorded } = file;
    if let Some(hash) = hash {
        if !station::is_sha256_hex(hash) {
            bail!(InvalidContent(format!(
                "invalid fingerprint {hash:?} for '{path}' — expected 64 lowercase hexadecimal characters"
            )));
        }
    }
    let holds = match status {
        CarryStatus::Unchanged => hash.is_some() && hash == recorded,
        // A file that is gone has no lines to compare, and one the stamp does
        // not cover has nothing to compare them with.
        CarryStatus::SameEdit => hash.is_some() && recorded.is_some(),
        CarryStatus::Rechecked | CarryStatus::Changed => true,
    };
    if !holds {
        bail!(InvalidContent(format!(
            "the {noun} station calls '{path}' {}, and the fingerprints it gives say otherwise",
            status.as_str()
        )));
    }
    Ok(())
}

/// The verdicts of every stamped station, refused unless each of them is about
/// the stamp and the ticket that are there now.
fn match_to_current_stamps<'a>(
    change: &str,
    stamped: &'a [CarryStation],
    judged: &BTreeMap<StationId, Judged<'_>>,
) -> Result<Vec<CarryVerdicts<'a>>> {
    if let Some(id) = judged.keys().find(|id| stamped.iter().all(|s| s.station.id != **id)) {
        bail!(moved(change, format!("there is no {} stamp any more", id.station().noun)));
    }
    let of_station = |current: &'a CarryStation| {
        let Some(judged) = judged.get(&current.station.id) else {
            bail!(moved(change, format!("there is a {} stamp they do not judge", current.station.noun)));
        };
        match_station(change, current, judged)?;
        Ok(CarryVerdicts { station: current, files: judged.files.values().map(|f| (*f).clone()).collect() })
    };
    stamped.iter().map(of_station).collect()
}

/// One station of [`match_to_current_stamps`].
fn match_station(change: &str, current: &CarryStation, judged: &Judged<'_>) -> Result<()> {
    let noun = current.station.noun;
    let rounds = current.ticket.as_ref().map(|t| t.rounds);
    if rounds != judged.ticket_rounds {
        let ticket = |rounds: Option<u64>| {
            rounds.map_or("no open ticket".to_string(), |n| format!("an open ticket of {n} round(s)"))
        };
        bail!(moved(change, format!("the {noun} station has {} and had {}", ticket(rounds), ticket(judged.ticket_rounds))));
    }
    let covered = current.covered();
    for (path, file) in &judged.files {
        if file.status == CarryStatus::Rechecked && !current.in_ticket(path) {
            bail!(InvalidContent(format!(
                "the {noun} station calls '{path}' rechecked, and no round of its open ticket covers that file"
            )));
        }
        if file.recorded.as_deref() != covered.get(path).copied().flatten() {
            bail!(moved(change, format!("the {noun} stamp records other content for '{path}'")));
        }
        // Only a file that needs a recheck may come from outside: the merge
        // edited it, and no station has looked at it.
        if !covered.contains_key(path) && file.status != CarryStatus::Changed {
            bail!(moved(change, format!("the {noun} station does not cover '{path}'")));
        }
    }
    if let Some(path) = covered.keys().find(|path| !judged.files.contains_key(**path)) {
        bail!(moved(change, format!("the {noun} station also covers '{path}'")));
    }
    Ok(())
}

/// The refusal of verdicts about a stamp or a ticket that is not there now.
fn moved(change: &str, what: String) -> Refusal {
    Refusal(format!(
        "the stamps of change '{change}' are not the ones that were compared — {what}; nothing was carried \
         over, run `speclink review carry` again"
    ))
}
