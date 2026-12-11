# RP30-16 Agent Compatibility Evidence

Checked 2026-12-11 on macOS ARM64. This record separates published client
versions from versions installed on the owner machine and from observed
RepoPilot integration evidence.

## Version and observation matrix

| Client | Current published version | Owner machine | Evidence and boundary |
|---|---|---|---|
| Cursor desktop | 3.33 on the official en-US download page | `cursor` CLI not on `PATH` | No native session on 3.33. Three earlier real-binary scripted hook-protocol tests do not establish current-client behavior. |
| Gemini CLI | 0.73.0 stable, released 2026-12-08 | 0.62.0 | The older extension was installed; its consumer-account sign-in was rejected. No MCP call or session on 0.73.0. |
| Google Antigravity CLI | 1.5.16, released 2026-11-24 | 1.2.15 | Native `repopilot_context` MCP call succeeded on 1.2.15. The current release was not tested. |
| GitHub Copilot CLI | 1.0.124 stable; 1.0.125-3 prerelease | `copilot` CLI not on `PATH` | No local CLI discovery or MCP call. The hosted coding-agent recipe is separate and has not produced an observed run or PR. |
| DeepSeek Harness CLI (`dsh`) | npm `latest` 0.2.2-rc.5; `alpha` 0.2.3-alpha.4 | 0.2.2-rc.1; Node 26.13.1 / npm 11.20.0 | Scripted local Messages endpoint; details below. Not a real model/provider session. |

Current-version sources: [Cursor download](https://cursor.com/en-US/download),
[Gemini CLI releases](https://github.com/google-gemini/gemini-cli/releases),
[Antigravity CLI changelog](https://antigravity.google/docs/changelog/?tab=cli),
[Copilot CLI releases](https://github.com/github/copilot-cli/releases),
[DeepSeek Harness releases](https://github.com/deepseek-ai/deepseek-harness/releases),
and [npm dist-tags](https://www.npmjs.com/package/@deepseek-ai/dsh).

The official localized Cursor download page showed 3.33; the plain `/download`
page result showed 3.31 on the same check date. The matrix records the explicit
en-US selector result and leaves current native compatibility unverified.
Antigravity's official changelog notes that version rollouts can take a few
days, so 1.5.16 is the latest listed release rather than a claim that it had
reached this host.

## DeepSeek Harness MCP/tool-call smoke

The selected DeepSeek client was the installed DeepSeek Harness CLI (`dsh`),
version 0.2.2-rc.1. Its default provider route required a credential; the
machine had no `DEEPSEEK_API_KEY`, so no real provider request was made. The
initial direct attempt stopped with `MISSING_CREDENTIAL` before an upstream
request.

To measure the client protocol without credentials, the smoke used an
ephemeral `DSH_HOME`, an untracked CLI patch for
`@deepseek-ai/dsh-mcp-client`, and a local HTTP/SSE stub on loopback. The stub
returned one fixed DeepSeek Messages `tool_use` for
`mcp__repopilot__repopilot_context`, then a fixed text response. The MCP server
command was the installed RepoPilot CLI 0.28.0 running
`repopilot mcp --root <item-16-worktree>`.

Observed result:

- `dsh --profile headless` exited 0 and made three requests to the loopback
  `/v1/messages` endpoint.
- The DSH model request advertised all six RepoPilot MCP tools, including
  `mcp__repopilot__repopilot_context`.
- DSH emitted `tool_call` and `tool_result` events; the tool result status was
  `completed` and appeared as a `tool_result` block in a subsequent model
  request.
- The command ended with `text` and `final` events; stderr was empty.
- The client patch, mock endpoint, and DSH session stayed under `/tmp`; no
  persistent client configuration or credentials were changed.

This is scripted local protocol evidence for MCP discovery, dispatch, and
result delivery by the installed DSH build. The model response was fixed by the
stub, so this does not verify real DeepSeek inference, provider authentication,
model-directed tool selection, quality, or the latest DSH release. The tested
RepoPilot server was the globally installed 0.28.0 CLI, not the current source
checkout.

At check time npm reported `@deepseek-ai/dsh-mcp-client` 0.0.1-rc.1 as its
`latest` tag. The isolated DSH profile listed only its shipped base/headless
bundles, so the version actually resolved inside the DSH bundle was not
independently reported.

## Sources and check results

- [DeepSeek Harness MCP client](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/mcp/mcp-client/README.md)
- [DeepSeek Harness Messages adapter](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/llm/llm-deepseek/src/adapter.ts)
- [Gemini CLI individual-account service announcement](https://github.com/google-gemini/gemini-cli/discussions/28017)

| Review | Result |
|---|---|
| Item 16 only, `cargo run --release ... review <worktree> --base feat/rp30-15-init-diagnostics --scope changed` | `REVIEW`; 4/4 files analyzed, 0 findings; no configured verification check applies to docs. |
| Required stacked dogfood, `cargo run --release ... review <worktree> --base origin/main --scope changed` | `REVIEW`; 76/100 analyzed, 1 unsupported, 23 policy-skipped, 0 findings; preview review-signals remain visible in earlier stacked code. |
| `git diff --check` / local Markdown-link existence check | Passed / all local links resolved. |
| Configured verification checks | None apply to these documentation paths; test suite and release-contract check not run. |

The static review does not substitute for the DSH protocol smoke above. The
stacked dogfood first screen identifies its limits and next action: inspect the
visible review signals and unsupported file before merging; it does not claim a
verified pass.
