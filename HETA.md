# Heta desktop bootstrap

Heta keeps the upstream Pi monorepo intact and adds a native Rust/GPUI host beside it.

## Current layout

```text
Cargo.toml
apps/desktop/        GPUI desktop application
crates/heta-core/    Heta state, project discovery, Pi RPC sidecar specification
packages/            upstream Pi monorepo
```

The desktop host discovers projects from `HETA_PROJECTS_ROOT`. If the variable is unset, the current working directory is used.

Pi remains the initial agent runtime. `heta-core::PiRpcSpec` launches the checked-out coding agent source through the repository-local `tsx` runner using `--mode rpc`, matching `packages/coding-agent/docs/rpc.md`. This lets the native host evolve without rewriting Pi first.

## Development

Install the existing Pi workspace dependencies first:

```bash
npm install --ignore-scripts
```

Start the native shell:

```bash
cargo run -p heta-desktop
```

Example with a projects root:

```powershell
$env:HETA_PROJECTS_ROOT = "D:\Projects"
cargo run -p heta-desktop
```

The bootstrap UI currently provides:

- Projects-root discovery and first-level Git repository listing
- Ask / Work / Squad run-mode state
- Full Access execution-profile state
- Configurable subagent limit
- Pi RPC readiness detection
- Dedicated surfaces reserved for editor/diff/browser, agent input, runtime, Squad, and execution controls

## Next implementation slices

1. Async Pi RPC transport with JSONL event streaming into GPUI.
2. Real agent input and streaming transcript.
3. PTY-backed terminal and persistent run journal.
4. LSP diagnostics and file/editor model.
5. Git status/diff/worktree model.
6. Browser and computer-use capability providers.
7. Squad scheduler with task DAG and isolated worktrees.

Keep Heta-specific code out of upstream Pi packages unless a capability cannot be exposed cleanly through RPC or an extension.
