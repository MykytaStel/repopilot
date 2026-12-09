use clap::{Args, ValueEnum};
use std::path::PathBuf;

#[derive(Args)]
pub struct SnapshotOptions {
    /// Path inside the repository to snapshot (defaults to the current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Explicit session lifecycle transition
    #[arg(long, value_enum, default_value_t = SnapshotTransitionArg::Start)]
    pub transition: SnapshotTransitionArg,

    /// Agent/client that owns this session
    #[arg(long, default_value = "cli")]
    pub client: String,

    /// Stable client session identifier; generated for a new CLI session when omitted
    #[arg(long)]
    pub session_id: Option<String>,

    /// Short pointer to the review result recorded when finishing a session
    #[arg(long)]
    pub result_ref: Option<String>,

    /// Store JSON read from stdin as the completed review result
    #[arg(long, conflicts_with = "result_ref")]
    pub result_stdin: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum SnapshotTransitionArg {
    #[default]
    Start,
    Resume,
    Finish,
}
