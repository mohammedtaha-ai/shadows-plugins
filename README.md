# Shadows plugins

Tools you add to [Shadows](https://github.com/mohammedtaha-ai/shadows) without rebuilding it.

> Nothing is released yet. The first plugin is in development; this page says how it will work.

A plugin is a small program that runs on your computer and gives your assistant a new ability.
Shadows will install, update and remove it from Settings, and you choose which agents may use it.

## Plugins

| Plugin | What it gives | State |
|---|---|---|
| **Shadows Computer** (`computer/`) | AYLUL uses your screen, mouse and keyboard when you ask her to | in development |

Shadows Computer is based on [Wingmode](https://github.com/mohammedtaha-ai/wingmode), which is
Apache-2.0 and MIT. Its licences and notices stay with the code. The Wingmode project does not
make or back it.

### Building Shadows Computer

On Windows, with [Rust](https://rustup.rs) and the C++ build tools of Visual Studio, from `computer/`:

```powershell
cargo test --workspace --locked
cargo build --release --locked -p shadows-computer
```

The program is `computer/target/release/shadows-computer.exe`; `shadows-computer serve` speaks MCP on
standard input and output. Do not let an assistant use it on a real desktop yet: it can still type
into the wrong window.

## How a plugin works

- It speaks the [Model Context Protocol](https://modelcontextprotocol.io) over standard input and
  output. It shares no code with Shadows.
- It has a `plugin.json`: the number of the file's own format, the plugin's name, version, platform
  and program, what it can reach, and whether it asks the person itself before a risky step.
- Its folder is a workspace of its own, with its own lockfile, checks and version.

```text
shadows-plugins/
  computer/      one folder for each plugin
  ...
```

## How it is kept safe

- Shadows will install only a package signed with our key and unchanged since.
- The signing key is never in this repository.
- `main` changes only through a pull request, and a published version's tag never moves.
- A plugin that can act on your computer stops before what sends, pays, deletes, runs a command or
  touches a password.

Found a hole? [SECURITY.md](SECURITY.md) says how to tell us privately.

## Taking part

The design and the open tasks are in Shadows:
[the plan](https://github.com/mohammedtaha-ai/shadows/blob/main/docs/aylul/specs/2026-12-31-computer-plugin-and-auto-review-design.md).
Work on a branch, open a pull request, and keep one plugin to a pull request. Raise a new plugin as
an issue first.
