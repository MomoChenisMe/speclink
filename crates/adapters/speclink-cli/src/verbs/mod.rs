//! The CLI's own command families, one file each. The verbs that read and
//! write specs are not here: speclink-checkout runs them, for the CLI and the
//! Node SDK alike.
//!
//! Family files never import each other — anything two families share is
//! lifted into `crate::common` or `crate::remote_base`. The one upward
//! dependency is toolchain's completion generation, which walks the
//! `crate::Cli` clap tree.

pub(crate) mod config;
pub(crate) mod connection;
pub(crate) mod init;
pub(crate) mod toolchain;
