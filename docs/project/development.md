# Development Worktrees

How to work on several BindPort branches at once without sharing ports or state.

## Setup

You need [mise](https://mise.jdx.dev) and an installed BindPort release.
[Paseo](https://github.com/getpaseo/paseo) is optional. Run this once in the
main checkout:

```sh
mise trust
scripts/setup-worktree.sh
```

The script installs the pinned tools and fetches dependencies. In a new
worktree it reuses the main checkout's `mise trust` approval only when
`mise.toml` is identical. Paseo runs it for you. If you create a worktree with
Git, run it yourself:

```sh
git fetch origin
git worktree add -b fix/example ../bindport-example origin/main
```

Give each worktree one branch, one pull request, and one stated scope. Keep the
main checkout on `main`.

## Two BindPorts

| | Registry | Used for |
| --- | --- | --- |
| Installed release | Shared by every project | Assigning ports to dev servers |
| Development build | One per worktree | The code you are changing |

`.cargo/config.toml` points everything Cargo starts at `target/dev-state`, so a
branch that changes the registry format cannot affect the installed release or
another worktree. It covers the registry, background dashboard state, and hook
approvals.

The setting does not apply when you:

- run `target/debug/bindport` directly;
- run Cargo from a directory outside this repository.

Both use the shared registry. Set `BINDPORT_REGISTRY_PATH` and `XDG_STATE_HOME`
yourself in those cases. Development builds still read your user fallback
config, and programs they start inherit the changed `XDG_STATE_HOME`.

## Run Dev Servers

The installed release assigns each worktree its own ports:

```sh
bindport run dashboard -- mise run dev-dashboard-static
bindport port dashboard
```

The development dashboard shows its own registry, so it starts empty. Add
entries with `cargo run -p bindport -- reserve web`.

If an installed release has a problem, run the same `mise` task without
`bindport run`.

## Paseo

`paseo.json` runs the setup script in new worktrees and adds these scripts:

| Script | What it does |
| --- | --- |
| `dashboard` | Serves the development dashboard with static asset reload |
| `docs` | Serves this documentation |
| `check` | Checks formatting and runs Clippy |
| `test` | Runs all Rust tests |
| `ci` | Runs the full local CI, one worktree at a time |

`ci` waits its turn because the startup-time check is sensitive to load.
`dashboard` does not restart on Rust changes because `watchexec` can outlive a
closed terminal. Restart the script, or use `mise run dev-dashboard` in your own
terminal.

Paseo runs the setup command from the branch it checks out. Review a pull
request from a fork before opening it in a worktree.

`stale` entries in `bindport status` are expected after Paseo stops a server,
and the next start reuses the port. `bindport clean` removes stopped and stale
entries for every project, so do not add it to worktree teardown.
