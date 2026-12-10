use super::decision::HookReviewDecision;
use crate::cli::ReviewHookClientArg;
use serde::Serialize;

#[derive(Serialize)]
struct ClaudeResponse<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    decision: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'a str>,
    #[serde(rename = "hookSpecificOutput")]
    hook_specific_output: ClaudeSpecificOutput<'a>,
}

#[derive(Serialize)]
struct ClaudeSpecificOutput<'a> {
    #[serde(rename = "hookEventName")]
    hook_event_name: &'static str,
    #[serde(rename = "additionalContext")]
    additional_context: &'a str,
}

#[derive(Serialize)]
struct CodexResponse<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    decision: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'a str>,
    #[serde(rename = "systemMessage")]
    system_message: &'a str,
}

#[derive(Serialize)]
struct GeminiResponse<'a> {
    decision: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'a str>,
    #[serde(rename = "systemMessage")]
    system_message: &'a str,
}

pub(super) fn print(client: ReviewHookClientArg, decision: &HookReviewDecision) {
    let message = decision.message();
    let json = match client {
        ReviewHookClientArg::ClaudeCode => serde_json::to_string(&ClaudeResponse {
            decision: decision.should_block.then_some("block"),
            reason: decision.should_block.then_some(message.as_str()),
            hook_specific_output: ClaudeSpecificOutput {
                hook_event_name: "Stop",
                additional_context: message.as_str(),
            },
        }),
        ReviewHookClientArg::Codex => serde_json::to_string(&CodexResponse {
            decision: decision.should_block.then_some("block"),
            reason: decision.should_block.then_some(message.as_str()),
            system_message: message.as_str(),
        }),
        ReviewHookClientArg::GeminiCli => serde_json::to_string(&GeminiResponse {
            decision: if decision.should_block {
                "deny"
            } else {
                "allow"
            },
            reason: decision.should_block.then_some(message.as_str()),
            system_message: message.as_str(),
        }),
    }
    .unwrap_or_else(|_| "{}".to_string());
    println!("{json}");
}
