use serde::{Deserialize, Serialize};

pub const SESSION_CONTRACT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Active,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BaselineState {
    CleanWorktree,
    SharedDirtyWorktree,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct WorktreeIdentity {
    pub id: String,
    pub root: String,
    pub git_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct ReviewBoundary {
    pub kind: String,
    pub base_revision: String,
    pub baseline_revision: String,
    pub baseline_ref: String,
    pub shared_scope: bool,
    pub attribution_limit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct SessionContract {
    pub version: u32,
    pub client: String,
    pub session_id: String,
    pub worktree: WorktreeIdentity,
    pub review_boundary: ReviewBoundary,
    pub baseline_state: BaselineState,
    pub status: SessionStatus,
    pub started_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_ref: Option<String>,
    /// Latest emitted blocking signal keys; cleared after a clean follow-up.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_hook_signals: Vec<String>,
    /// Workspace revision used to make a repeated Stop idempotent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_review_revision: Option<String>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum RecoveryAction {
    StartNewSession,
    RepairSessionRecord,
    RestoreRecordedWorktree,
    ResumeRecordedIdentity,
}

impl RecoveryAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StartNewSession => "start_new_session",
            Self::RepairSessionRecord => "repair_session_record",
            Self::RestoreRecordedWorktree => "restore_recorded_worktree_or_start_new_session",
            Self::ResumeRecordedIdentity => "resume_recorded_client_and_session_id",
        }
    }
}
