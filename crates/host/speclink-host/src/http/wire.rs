//! Engine outcomes as protocol types (design D4, moved here from the demo
//! server): typed field mapping, no raw JSON.

use speclink_core::analyzer::{AnalyzeReport, Msg};
use speclink_core::command::{EvidenceShowOutcome, FileVerdict, ShowChange, StampVerdicts};
use speclink_core::discuss::DiscussionInfo as EngineDiscussionInfo;
use speclink_core::instructions as engine;
use speclink_core::listing::ListChangeJson;
use speclink_core::plan::Plan;
use speclink_core::station::{CarryStation, CarryStatus, Round, StationId, StationProgress, StationStatus};
use speclink_core::status::StatusReport;
use speclink_core::tasks::EvidenceEntry as EngineEvidenceEntry;
use speclink_core::trace::TraceReport;
use speclink_protocol::query::{
    AnalyzeDimension, AnalyzeFinding, AnalyzeMsg, AnalyzeReportResponse, ApplyInstructions, ArchivedChangeResponse,
    ArtifactInstructions,
    ArtifactStatus, ChangeEvidenceResponse, ChangeStatus, ChangeSummary, DependencyEntry, DiscussionInfo,
    EvidenceEntry, PlanChangeEntry, PlanOverlap, PlanRequirementOverlap, PlanResponse, PlanSkipped,
    PlanUnpromotedCut, PlanWave, Progress, StampedStation, StampedTicket, StationPhase, StationState, TaskEntry, TraceChange, TraceDiscussion,
    TraceEvidenceTask, TracePromotedChange, TraceRequirement, TraceResponse,
};
use speclink_protocol::command::{
    FileVerdictDto, ReviewFindingDto, ReviewRoundDto, ReviewRulesDto, ReviewScopeEntryDto, StationVerdictsDto,
};
use super::error::HttpError;
use crate::documents::ChangeExtras;

/// A station's status as the wire's object. The scope and the missing files
/// go out only with the single change: a list item never carries them.
pub(crate) fn station_state(status: &StationStatus, single_change: bool) -> StationState {
    let (scope, missing) = match single_change {
        true => (
            status.scope.iter().map(|e| ReviewScopeEntryDto { path: e.path.clone(), hash: e.hash.clone() }).collect(),
            status.missing.clone(),
        ),
        false => (Vec::new(), Vec::new()),
    };
    StationState {
        state: match status.progress {
            StationProgress::None => StationPhase::None,
            StationProgress::InProgress => StationPhase::InProgress,
            StationProgress::Stamped => StationPhase::Stamped,
            StationProgress::NotPassed => StationPhase::NotPassed,
        },
        stamped_at: status.stamped_at.clone(),
        stamped_by: status.stamped_by.clone(),
        stamped_with: status.stamped_with.clone(),
        rounds: status.rounds,
        tasks_total: status.tasks_total,
        commit: status.commit.clone(),
        scope,
        outstanding: status.outstanding,
        stamped_at_time: status.stamped_at_time.clone(),
        missing,
        carried_at: status.carried_at.clone(),
    }
}

/// One station of the carry gate as the wire's stamped station.
pub(crate) fn stamped_station(s: CarryStation) -> StampedStation {
    StampedStation {
        station: s.station.noun.to_string(),
        scope: s.scope.into_iter().map(|e| ReviewScopeEntryDto { path: e.path, hash: e.hash }).collect(),
        ticket: s.ticket.map(|t| StampedTicket { rounds: t.rounds, paths: t.paths }),
    }
}

/// One station's verdicts as the command takes them. The two closed sets come
/// as text: a value outside them is the caller's error.
pub(crate) fn stamp_verdicts(s: StationVerdictsDto) -> Result<StampVerdicts, HttpError> {
    let station = StationId::parse(&s.station).ok_or_else(|| {
        HttpError::invalid_argument(format!("station must be 'review' or 'verify', got '{}'", s.station))
    })?;
    let file = |f: FileVerdictDto| {
        let status = CarryStatus::parse(&f.status).ok_or_else(|| {
            HttpError::invalid_argument(format!(
                "status must be 'unchanged', 'rechecked', 'sameEdit' or 'changed', got '{}'",
                f.status
            ))
        })?;
        Ok(FileVerdict { path: f.path, status, hash: f.hash, recorded: f.recorded })
    };
    let files = s.files.into_iter().map(file).collect::<Result<_, HttpError>>()?;
    Ok(StampVerdicts { station, ticket_rounds: s.ticket_rounds, files })
}

/// `show`'s payload of an archived change as the wire's archived read, its
/// documents left out; `None` for a payload without an archive record.
/// `readyAt` follows the rule of the single change.
pub(crate) fn archived_change(c: ShowChange) -> Option<ArchivedChangeResponse> {
    let counts = c.task_counts();
    let archived = c.archived?;
    let station = |status: Option<StationStatus>| status.filter(StationStatus::is_recorded).map(|s| station_state(&s, true));
    let (landed_commit, landed_at, landed_by) = match c.landed {
        Some(landed) => (Some(landed.commit), Some(landed.at), landed.by),
        None => (None, None, None),
    };
    let (claimed_by, claimed_by_id, claimed_at) = match c.claimed {
        Some(claimed) => (Some(claimed.by), claimed.by_id, claimed.at),
        None => (None, None, None),
    };
    Some(ArchivedChangeResponse {
        name: c.name,
        archived_as: archived.dated_name,
        archived_at: archived.at,
        archived_by: archived.by,
        schema_name: c.schema,
        created: c.created,
        from_discussions: c.from_discussions,
        restale_from: c.restale_from,
        delta_capabilities: c.delta_capabilities,
        review: station(c.review),
        verify: station(c.verify),
        branch: c.branch,
        landed_commit,
        landed_at,
        landed_by,
        fields: c.fields,
        created_by: c.created_by,
        created_by_id: c.created_by_id,
        claimed_by,
        claimed_by_id,
        claimed_at,
        started_at: c.started_at,
        ready_at: speclink_core::model::shown_ready_at(c.ready_at.as_deref(), counts.complete, counts.total)
            .filter(|_| c.meta_readable),
        meta_unreadable: !c.meta_readable,
    })
}

/// The documents [`change_summary`] reads, in the order it takes them apart.
pub(crate) const SUMMARY_DOCS: [&str; 2] = ["proposal.md", "design.md"];

/// `extras` carries the texts of [`SUMMARY_DOCS`].
pub(crate) fn change_summary(change: ListChangeJson, extras: Option<&ChangeExtras<2>>) -> ChangeSummary {
    let meta = extras.map(|e| &e.meta);
    let docs = extras.map(|e| &e.docs);
    let progress = meta.map(|m| {
        speclink_core::model::Progress::of(
            m.started_at.as_deref(),
            m.ready_at.as_deref(),
            change.completed_tasks,
            change.total_tasks,
        )
    });
    ChangeSummary {
        why_excerpt: docs.and_then(|[proposal, _]| speclink_core::listing::why_excerpt(proposal)),
        open_questions: docs.and_then(|[_, design]| speclink_core::listing::open_question_count(design)),
        stage: progress.as_ref().map(|p| p.stage.as_str().to_string()),
        created_by_id: meta.and_then(|m| m.created_by_id.clone()),
        ready_at: progress.and_then(|p| p.ready_at),
        review: extras.map(|e| station_state(&e.review, false)),
        verify: extras.map(|e| station_state(&e.verify, false)),
        branch: meta.and_then(|m| m.branch.clone()),
        landed_commit: meta.and_then(|m| m.landed_commit.clone()),
        name: change.name,
        summary: change.summary,
        status: change.status,
        completed_tasks: change.completed_tasks,
        total_tasks: change.total_tasks,
        restale_from: change.restale_from,
        meta_error: change.meta_error,
        repo: None,
        lifecycle: None,
        claimed_by: meta.and_then(|m| m.claimed_by.clone()),
        claimed_by_id: meta.and_then(|m| m.claimed_by_id.clone()),
        claimed_at: meta.and_then(|m| m.claimed_at.clone()),
        started_at: meta.and_then(|m| m.started_at.clone()),
        created_by: meta.and_then(|m| m.created_by.clone()),
        created: meta.and_then(|m| m.created.clone()),
        from_discussions: meta.map(|m| m.from_discussions()).unwrap_or_default(),
        delta_capabilities: change.delta_capabilities,
        modified_at: change.modified_at,
        // The Engine read them from the data file its list already reads.
        fields: change.fields,
    }
}

/// The evidence of one change. Each entry is taken apart field by field, so a
/// field the Engine adds does not compile until the wire carries it.
pub(crate) fn change_evidence(shown: EvidenceShowOutcome) -> ChangeEvidenceResponse {
    let entries = shown
        .entries
        .into_iter()
        .map(|entry| {
            let EngineEvidenceEntry { task_id, task_desc, actor, repo, head_commit, touched_files, recorded_at } = entry;
            EvidenceEntry { task_id, task_desc, actor, repo, head_commit, touched_files, recorded_at }
        })
        .collect();
    ChangeEvidenceResponse { change: Some(shown.change), entries, archived_as: shown.archived_as }
}

/// A capability's provenance chain, field for field.
pub(crate) fn trace(report: TraceReport) -> TraceResponse {
    TraceResponse {
        capability: report.capability,
        requirements: report
            .requirements
            .into_iter()
            .map(|r| TraceRequirement { name: r.name, source: r.source })
            .collect(),
        changes: report
            .changes
            .into_iter()
            .map(|c| TraceChange {
                name: c.name,
                archived_dir: c.archived_dir,
                from_discussion: c.from_discussion,
                evidence: c.evidence.map(|tasks| {
                    tasks.into_iter().map(|t| TraceEvidenceTask { task_id: t.task_id, files: t.files }).collect()
                }),
            })
            .collect(),
        discussions: report
            .discussions
            .into_iter()
            .map(|d| TraceDiscussion {
                slug: d.slug,
                archived: d.archived,
                promoted_to: d
                    .promoted_to
                    .into_iter()
                    .map(|p| TracePromotedChange { change: p.change, capabilities: p.capabilities })
                    .collect(),
            })
            .collect(),
    }
}

pub(crate) fn change_status(report: StatusReport) -> ChangeStatus {
    ChangeStatus {
        change_name: report.change_name,
        schema_name: report.schema_name,
        is_complete: report.is_complete,
        apply_requires: report.apply_requires,
        artifacts: report
            .artifacts
            .into_iter()
            .map(|a| ArtifactStatus {
                id: a.id,
                output_path: a.output_path,
                status: a.status,
                required: a.required,
                missing_deps: a.blocked_by,
                version: None,
            })
            .collect(),
        status_version: None,
        repo: None,
        lifecycle: None,
        claimed_by: None,
        claimed_by_id: None,
        claimed_at: None,
        created: None,
        from_discussions: Vec::new(),
        delta_capabilities: Vec::new(),
        created_by: None,
        created_with: None,
        started_at: None,
        started_by: None,
        review: None,
        verify: None,
        branch: None,
        landed_commit: None,
        landed_at: None,
        landed_by: None,
        fields: Default::default(),
        created_by_id: None,
        ready_at: None,
    }
}

pub(crate) fn apply_instructions(apply: engine::ApplyInstructions) -> ApplyInstructions {
    ApplyInstructions {
        change_name: apply.change_name,
        change_dir: apply.change_dir,
        schema_name: apply.schema_name,
        context_files: apply.context_files,
        progress: Progress {
            total: apply.progress.total,
            complete: apply.progress.complete,
            remaining: apply.progress.remaining,
            code_total: apply.progress.code_total,
            code_complete: apply.progress.code_complete,
            code_remaining: apply.progress.code_remaining,
        },
        tasks: apply.tasks.into_iter().map(task_entry).collect(),
        state: apply.state,
        missing_artifacts: apply.missing_artifacts,
        locale: apply.locale,
        tdd: apply.tdd,
        audit: apply.audit,
        instruction: apply.instruction,
    }
}

pub(crate) fn artifact_instructions(instr: engine::ArtifactInstructions) -> ArtifactInstructions {
    ArtifactInstructions {
        change_name: instr.change_name,
        artifact_id: instr.artifact_id,
        schema_name: instr.schema_name,
        change_dir: instr.change_dir,
        output_path: instr.output_path,
        description: instr.description,
        instruction: instr.instruction,
        context: instr.context,
        rules: instr.rules,
        locale: instr.locale,
        template: instr.template,
        dependencies: instr
            .dependencies
            .into_iter()
            .map(|d| DependencyEntry { id: d.id, done: d.done, path: d.path, description: d.description })
            .collect(),
        unlocks: instr.unlocks,
    }
}

fn task_entry(task: engine::TaskJson) -> TaskEntry {
    TaskEntry { id: task.id, description: task.description, done: task.done, manual: task.manual }
}

fn analyze_msg(m: Msg) -> AnalyzeMsg {
    AnalyzeMsg { key: m.key, params: m.params }
}

pub(crate) fn analyze_report(report: AnalyzeReport) -> AnalyzeReportResponse {
    AnalyzeReportResponse {
        change_id: report.change_id,
        dimensions: report
            .dimensions
            .into_iter()
            .map(|d| AnalyzeDimension { dimension: d.dimension, status: d.status, finding_count: d.finding_count })
            .collect(),
        findings: report
            .findings
            .into_iter()
            .map(|f| AnalyzeFinding {
                id: f.id,
                dimension: f.dimension,
                severity: f.severity,
                location: f.location,
                summary: f.summary,
                recommendation: f.recommendation,
                summary_msg: analyze_msg(f.summary_msg),
                recommendation_msg: analyze_msg(f.recommendation_msg),
            })
            .collect(),
        artifacts_analyzed: report.artifacts_analyzed,
        artifacts_missing: report.artifacts_missing,
    }
}

pub(crate) fn plan(plan: Plan) -> PlanResponse {
    PlanResponse {
        waves: plan.waves.into_iter().map(|w| PlanWave { index: w.index, changes: w.changes }).collect(),
        changes: plan
            .changes
            .into_iter()
            .map(|c| PlanChangeEntry {
                name: c.name,
                wave: c.wave,
                stage: c.stage.as_str().to_string(),
                depends_on: c.depends_on,
                overlaps: c
                    .overlaps
                    .into_iter()
                    .map(|o| PlanOverlap { change: o.change, capabilities: o.capabilities })
                    .collect(),
                blocked_by: c.blocked_by,
                ready: c.ready,
                requirement_overlap: c
                    .requirement_overlap
                    .into_iter()
                    .map(|o| PlanRequirementOverlap {
                        change: o.change,
                        capability: o.capability,
                        requirement: o.requirement,
                        own_operation: o.own_operation.as_str().to_string(),
                        other_operation: o.other_operation.as_str().to_string(),
                        conflict: o.conflict,
                    })
                    .collect(),
                archive_after: c.archive_after,
            })
            .collect(),
        next: plan.next,
        skipped: plan.skipped.into_iter().map(|s| PlanSkipped { change: s.change, reason: s.reason }).collect(),
        unpromoted_cuts: plan
            .unpromoted_cuts
            .into_iter()
            .map(|c| PlanUnpromotedCut {
                discussion: c.discussion,
                cut: c.cut,
                title: c.title,
                changes: c.changes,
                unpromoted: c.unpromoted,
            })
            .collect(),
        // The route that computed a strict plan sets the mark.
        strict_overlap: false,
    }
}

pub(crate) fn review_round(r: &Round) -> ReviewRoundDto {
    ReviewRoundDto {
        index: r.index as u64,
        phase: r.phase.map(|p| p.as_str().to_string()),
        patch_hash: r.patch_hash.clone(),
        rules: r.rules.as_ref().map(|rules| ReviewRulesDto {
            baseline: rules.baseline.as_str().to_string(),
            critical: rules.critical.clone(),
            warning: rules.warning.clone(),
            suggestion: rules.suggestion.clone(),
        }),
        scope: r.scope.clone(),
        findings: r
            .findings
            .iter()
            .map(|f| ReviewFindingDto { severity: f.severity.as_str().to_string(), path: f.path.clone(), text: f.text.clone() })
            .collect(),
    }
}

/// One engine discussion info → wire DTO with `promotedTo`, `concluded` and
/// `hold` filled from the engine's own projection: `DiscussionInfo` carries
/// the three as `serde(skip)` fields (parsed from that info's own record,
/// live or archived, so a reused slug never answers for its namesake), kept
/// out of the CLI's JSON so it stays byte-identical. `concluded` and `hold`
/// are always filled: an absent key means "old server", never false.
pub(crate) fn discussion(info: EngineDiscussionInfo) -> DiscussionInfo {
    DiscussionInfo {
        slug: info.slug,
        topic: info.topic,
        status: info.status,
        rounds: info.rounds,
        created: info.created,
        created_by: info.created_by,
        created_by_id: info.created_by_id,
        modified_at: info.modified_at,
        kind: info.kind,
        promoted_to: info.head.promoted_to,
        concluded: Some(info.concluded),
        hold: Some(info.head.hold),
        path: info.path,
        archived: info.archived,
        fields: info.fields,
    }
}

pub(crate) fn discussions(infos: Vec<EngineDiscussionInfo>) -> Vec<DiscussionInfo> {
    infos.into_iter().map(discussion).collect()
}

/// The artifact id → change-relative document path (the `artifact cat`
/// vocabulary), mirroring the Engine's mapping.
pub(crate) fn artifact_rel_path(artifact: &str) -> Option<String> {
    match artifact {
        "proposal" => Some("proposal.md".to_string()),
        "design" => Some("design.md".to_string()),
        "tasks" => Some("tasks.md".to_string()),
        _ => artifact
            .strip_prefix("specs/")
            .filter(|cap| !cap.is_empty() && !cap.contains('/'))
            .map(|cap| format!("specs/{cap}/spec.md")),
    }
}
