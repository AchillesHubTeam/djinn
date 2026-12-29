# Codex Discord Agent (Rust)

A Discord bot that runs the local Codex CLI in a working directory and replies with streamed Codex output.

## Prerequisites

- Rust toolchain (stable)
- Discord bot token and application configured
- `codex` CLI installed and available on `PATH`

## Environment

Create a `.env` file in `codex-rs/` (or export variables in your shell):

```env
DISCORD_TOKEN=your_bot_token
CODEX_WORKING_DIR=D:\path\to\workspace
CODEX_BIN=codex
CODEX_MODEL=                   # optional, e.g. gpt-5
CODEX_ARGS=                    # optional extra CLI args
CODEX_TIMEOUT_SECS=300         # optional
CODEX_GUILD_ID=                # optional; set for faster guild-scoped command registration
CODEX_MAX_ATTACHMENT_BYTES=8388608
CODEX_TOOL_APPROVAL_MODE=discord   # discord | auto_approve | auto_deny
CODEX_TOOL_APPROVAL_TIMEOUT_SECS=120
CODEX_TOOL_APPROVAL_TIMEOUT_ACTION=deny  # deny | approve
CODEX_APPROVAL_REQUESTER_ONLY=true
```

Notes:
- `CODEX_WORKING_DIR` is the Codex workspace root the bot operates in.
- `CODEX_TOOL_APPROVAL_MODE=discord` prompts in Discord for command/patch approvals; other modes auto-resolve.

## Build

```powershell
cd codex-rs
cargo build --release
```

## Run

```powershell
cd codex-rs
cargo run --release
```

The bot registers slash commands on startup (guild-scoped if `CODEX_GUILD_ID` is set, otherwise global).

## Slash Commands

- `/codex <prompt>` — Run a Codex prompt in the configured working directory. Accepts optional attachments.
- `/ping` — Health check.
- `/whitelist <action> <user>` — Manage the user allowlist. **Owner-only.** Actions: `add`, `remove`.
- `/rolewhitelist <action> <role>` — Manage the role allowlist. **Owner-only.** Actions: `add`, `remove`.

Only the bot owner can use `/whitelist` and `/rolewhitelist`. Non-owners are rejected.

## Safety Model

- **Allowlists**: Users must be on the user allowlist or hold an allowlisted role to invoke `/codex` (and be permitted by command checks). Owner always retains control.
- **Owner-only admin**: Allowlist mutations (`/whitelist`, `/rolewhitelist`) are restricted to the bot owner.
- **Tool approval gate**: When Codex requests command execution or file-change approval, the bot can require an explicit Discord approval decision (`CODEX_TOOL_APPROVAL_MODE=discord`) with configurable timeout and timeout action.
- **Scoped workspace**: Codex runs with `CODEX_WORKING_DIR` as its working directory.
- **Audit logging**: Invocations and outcomes are written to the configured log file (see `CODEX_LOG_FILE`).

## Tool / Action Categories

Codex requests surfaced for approval fall into:
- **Command execution** — shell/command runs requested by Codex (approval shows command context).
- **File changes** — patch/apply-patch style edits (approval shows change summary).
- **Other tool calls** — reported in streamed output (no separate approval prompt unless surfaced as command/file change).

Attachment handling supports image and text-like inputs; images are passed to Codex, text attachments are inlined into the prompt (size-limited by `CODEX_MAX_ATTACHMENT_BYTES`).
