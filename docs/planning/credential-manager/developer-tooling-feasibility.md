# Developer tooling integration feasibility

Status: **planning research for V1-07 ([#142](https://github.com/atishay-kasliwal/Atriveo/issues/142)), proposal only.** Sources were checked on 2026-12-11 and are linked below. Nothing here is implemented, and no tool, extension or server has been published. Spoofing risks feed the threat-model extension V8-01 ([#207](https://github.com/atishay-kasliwal/Atriveo/issues/207)).

## Summary

| Integration | Feasible? | Recommended path | Main risk |
|---|---|---|---|
| CLI (V6-01, #191) | Yes | One Rust binary shipped inside the desktop app, with an opt-in "install command-line tool" action. Homebrew and winget later with #87/#88 | A same-user process can run the CLI. Pairing and desktop approvals are the control, not the binary |
| Local IPC (V2-06, #149) | Yes | Unix domain socket in the app's private data directory on macOS. Named pipe with a current-user-only security descriptor on Windows | Socket or pipe squatting and same-user impersonation |
| VS Code extension (V6-04, #194) | Yes | Publish one `.vsix` to the VS Code Marketplace and Open VSX | Extension supply chain and marketplace review |
| Cursor (V6-04) | Yes, through Open VSX | Same `.vsix` on Open VSX. Cursor adds its own verification and an indexing delay | Users finding unofficial copies; publish a verified namespace |
| Codex (V6-05, #195) | Yes | Local stdio MCP server entry in `config.toml`, plus `atriveo run` for commands | Config file shared by the CLI, IDE extension and app: never place secrets in it |
| Claude Code (V6-05) | Yes | `claude mcp add atriveo -- atriveo mcp` (stdio, local or user scope) | Project-scope `.mcp.json` is committed to Git: never place secrets in it |
| Other MCP clients (V6-06, #196) | Yes, for clients that launch stdio servers | Same stdio server | Prompt injection asking the agent to reveal secrets |

## CLI distribution

- **Bundled binary.** Ship `atriveo` inside the signed desktop app so versions always match. Offer a menu action that links it into a user PATH directory. On macOS that is a symlink in a user-writable bin folder. On Windows it means adding the app's CLI folder to the user PATH. No administrator rights and no automatic dotfile edits (V6-03).
- **Package managers later.** Homebrew and winget distribution is already planned for the main app (#87, #88). The CLI can ride the same channels.
- **Output rules** from the Infisical study: values are printed only with an explicit `--reveal`, with a warning when stdout is not a terminal.

## Local IPC: one protocol, two transports

| | macOS | Windows |
|---|---|---|
| Transport | Unix domain socket in the app's private data folder, permission `0600`, folder `0700` | Named pipe whose security descriptor grants access only to the current user SID, with remote clients rejected |
| Peer identity hint | `getpeereid` for the user ID and `LOCAL_PEERPID` for the process ID, then code-signature checks on the peer binary | `GetNamedPipeClientProcessId`, then Authenticode checks on the peer binary |
| Squatting defense | Create the socket inside a private folder that only the app creates | Create the first pipe instance exclusively (`FILE_FLAG_FIRST_PIPE_INSTANCE`) at startup and refuse to start if the name is taken |
| Browser path | Native messaging host proxy, a thin binary that forwards to the socket | Same, with registry-based host registration |

Peer process and signature checks are **hints, not proof**. A process running as the same user can inject into or impersonate another process. Every client must therefore also pair once (verification code confirmed in the desktop app), use per-client keys, and go through the broker's grants and prompts (V2-05).

## VS Code and Cursor

- Package one extension with `@vscode/vsce` and publish it to the **VS Code Marketplace** and **Open VSX**. Cursor installs third-party extensions from Open VSX, not from Microsoft's marketplace ([Cursor extensions docs](https://cursor.com/docs/configuration/extensions)).
- Cursor applies its own security and compatibility verification, and there is an indexing delay before a new Open VSX release shows up in Cursor search. Plan releases around that, and keep `engines.vscode` compatible with Cursor's VS Code base.
- Publish under a verified Open VSX namespace so look-alike extensions are easier to spot.
- The extension holds no vault logic. It talks to the broker over local IPC, inserts references such as `${atriveo:OPENAI_API_KEY}` instead of values, and runs or debugs through `atriveo run`.

## AI coding agents and MCP

### How the clients load local servers

- **Codex** reads MCP servers from `config.toml` (`~/.codex/config.toml`, or a trusted project's `.codex/config.toml`), using `[mcp_servers.<name>]` tables with `command` and `args` for stdio servers. One file is shared by the Codex CLI, the IDE extension and the app ([Codex MCP docs](https://developers.openai.com/codex/mcp)).
- **Claude Code** adds stdio servers with `claude mcp add <name> -- <command>`. Project scope writes `.mcp.json` at the repository root, which is meant to be committed. User scope is personal ([Claude Code MCP docs](https://code.claude.com/docs/en/mcp)).

### Design consequences

1. **Stdio first.** Each client launches `atriveo mcp`, which connects to the desktop over local IPC. No listening HTTP port is needed, which avoids exposing a local web endpoint.
2. **Configuration never contains secrets.** Both clients store server definitions in files that may be shared or committed. The Atriveo entry needs only the command, and pairing happens in the desktop app.
3. **Injection by default.** Tools such as `run_with_secrets` start the command with secrets in its environment and mask known values in the output, so values do not enter the model's context (V6-05). Listing returns names only.
4. **Human approval that the agent cannot answer.** Approvals appear in the desktop app, naming the client, scope and command. Treat every agent request as possibly prompt-injected.
5. **Identity.** MCP clients identify themselves during the protocol handshake, but any process can claim any name. Use the pairing record as identity and show the claimed name only as a label.

## Open items for other issues

- Exact peer-credential behavior and signature checks need spikes on both OSes (V1-06, #141).
- Output masking cannot catch transformed values, such as base64-encoded secrets. Document this in V6-02.
- Agent sandboxes may block local sockets or pipes. Test with each client's default sandbox settings during V6-05.

Sources: [Codex MCP documentation](https://developers.openai.com/codex/mcp), [Claude Code MCP documentation](https://code.claude.com/docs/en/mcp), [Cursor extensions documentation](https://cursor.com/docs/configuration/extensions).
