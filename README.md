# Shadows plugins

Skills and connections for working with [Shadows](https://github.com/mohammedtaha-ai/shadows) from Claude
Code and Codex.

| Plugin | What it gives |
|---|---|
| `shadows` | The connection to a running Shadows, the `using-shadows` skill that teaches an agent the app, and `system-analysis` for designing before planning |
| `shadows-design` | `product-design` and `arabic-interfaces`, for the Shadows designer or any agent that draws screens |

## Claude Code

```sh
claude plugin marketplace add mohammedtaha-ai/shadows-plugins
claude plugin install shadows@shadows
claude plugin install shadows-design@shadows
```

## Codex

```sh
codex plugin marketplace add mohammedtaha-ai/shadows-plugins
codex plugin add shadows@shadows
codex plugin add shadows-design@shadows
```

## Connecting

In Shadows, open Settings, External agents, and create a connection. Start the CLI with its token in
`SHADOWS_TOKEN` (and `SHADOWS_URL` when Shadows is not at `http://127.0.0.1:4318`).

The Planner and the designer that Shadows opens itself need none of this to work: they are already
connected. Installing `shadows-design` in your CLI gives your designer its skills too.
