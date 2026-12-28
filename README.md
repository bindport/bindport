# BindPort

BindPort is a proxy-neutral local development port registry, allocator, and
runner. It is meant to wrap development commands, assign a stable local port,
record which project/service/worktree owns that port, and emit config fragments
for an existing proxy such as Traefik.

BindPort does not aim to become the local edge proxy. By default it should not
bind 80/443, install certificates, mutate DNS, edit `/etc/hosts`, or require a
root-owned daemon.

## Current Status

BindPort is in pre-1.0 stable-candidate development. Cargo/npm manifests, not
this README, are the source-version authority. Release metadata maps the same
Rust CLI across Cargo, npm, GitHub Release binaries, `cargo binstall`, the
Homebrew tap, and mise/ubi; availability still depends on publishing the
specific version. See [Install BindPort](docs/getting-started/install.md) for channel
and verification boundaries.

Install globally with Cargo:

```sh
cargo install bindport
```

Or install the matching GitHub Release binary with `cargo binstall`:

```sh
cargo binstall bindport
```

Or install it as a JavaScript project dependency:

```sh
npm install --save-dev bindport
```

Then run the CLI directly or from project scripts:

```sh
bindport --help
bindport doctor
bindport dashboard serve
bindport -- sh -c 'echo "$PORT"'
```

The current source tree includes:

- Rust Cargo workspace with `bindport` plus core, dashboard, registry, runner,
  and adapter crates.
- CLI support for `--help`, `--version`, `status`, `open`, `config explain`,
  `config validate`, `doctor`, `clean`, `dashboard`, `port`, `reserve`,
  `release`, and one-shot `bindport -- <command>` command wrapping.
- Optional config discovery from `.bindport.toml`, `.bindport.json`, or
  `.bindport.yaml`, with a fallback user config in the XDG config directory.
- Basic project/service identity resolution from environment, config,
  package-manager workspaces, `package.json`, command inference, and
  `bindport run <service> -- ...`, with git branch/worktree metadata recorded
  when available.
- Service command, argument, and env templates through `[[services]].command`,
  `[[services]].args`, `[[services]].env`, and `bindport run --env`, including
  scoped active/reserved sibling references in configured command, argument,
  and env templates plus own-service route metadata.
- Basic SQLite-backed lease/run/output recording with `bindport status --json`
  and grouped inventory through `bindport list --json`, including reserved
  leases for processes BindPort does not wrap.
- `bindport doctor` diagnostics for config, registry, effective identity,
  active registry ports, known registry listener conflicts, unknown OS listener
  conflicts, and the next candidate port.
- `bindport doctor outputs` diagnostics for configured output templates, target
  hosts, output roots, ownership rows, and planned render paths without writing
  files.
- Built-in `bindport-traefik`, `bindport-caddy`, `bindport-nginx`,
  `bindport-haproxy`, `bindport-json-snapshot`, and `bindport-env-local` output
  templates through the normal owned-output
  pipeline, with custom text templates for file-based integrations such as TCP
  forwarder config, local cluster manifests, and JSON bridge inputs.
- `bindport clean` registry cleanup for stopped and stale entries, with dry-run
  and JSON output options.
- Local dashboard API and embedded UI for active, stopped, and stale registry
  entries, including URL copy/open actions, optional token auth, scoped
  stopped/stale cleanup, and service-style `start` / `status` / `stop`
  controls.
- MIT license, security policy, third-party notices stub, CI/audit/release
  workflows, and local `mise` tasks.
- npm wrapper plus Linux/macOS x64/arm64 platform packages for installing
  native binaries through JavaScript package managers.
- Release artifacts for bash, zsh, and fish shell completions plus a
  `bindport.1` man page.
- Example `.bindport.toml`, `.bindport.json`, and `.bindport.yaml` files.

The current support target is Linux and macOS-style local development. Windows
is post-1.0 and is not claimed as supported yet. See
[Platform Support](docs/reference/platform-support.md) for the supported OS, package,
path, and process behavior.

The runner and dashboard are available from Cargo, npm project scripts, or a
source checkout:

```sh
bindport -- next dev
bindport dashboard serve
npm exec -- bindport --help
cargo run -p bindport -- -- next dev
cargo run -p bindport -- dashboard serve
```

It probes TCP loopback (IPv4 and IPv6) for a currently-free port from
`29000-29999`, prefers the previous port for the same project/service/worktree
identity when it is still free, otherwise scans from a stable identity-based
offset, injects `PORT=<assigned>`, inherits child stdio, forwards Unix
SIGINT/SIGTERM to the child, and returns normal child exit codes unchanged.
Unix signal termination is reported as `128 + signal`; BindPort-owned failures
use `1`, which is not reserved from children. See the
[CLI stability contract](docs/reference/cli-stability.md). The
runner is probe-then-spawn, so another process can still claim the port
before the child binds. BindPort makes up to three retries after the initial
attempt, using another port when the child fails immediately and the assigned
port is then occupied; stronger lease-based coordination remains future work.

From a source checkout, use Cargo directly:

```sh
cargo run -p bindport -- --help
cargo run -p bindport -- doctor
cargo run -p bindport -- init
cargo run -p bindport -- init --user
cargo run -p bindport -- status --json
cargo run -p bindport -- list --json
cargo run -p bindport -- registry export
cargo run -p bindport -- open web --print
cargo run -p bindport -- port web
cargo run -p bindport -- clean --dry-run
cargo run -p bindport -- reserve web
cargo run -p bindport -- release web
cargo run -p bindport -- dashboard serve
cargo run -p bindport -- doctor outputs
cargo run -p bindport -- templates list
cargo run -p bindport -- templates export bindport-traefik
cargo run -p bindport -- templates export bindport-caddy
cargo run -p bindport -- templates export bindport-nginx
cargo run -p bindport -- templates export bindport-haproxy
cargo run -p bindport -- templates export bindport-json-snapshot
cargo run -p bindport -- render --dry-run
cargo run -p bindport -- render --diff
cargo run -p bindport -- render --repair
cargo run -p bindport -- run web -- sh -c 'echo "$PORT"'
cargo run -p bindport -- run web --env NEXT_PUBLIC_BINDPORT_URL='{route_url}' --hostname '{branch}.{project}.localhost' -- sh -c 'echo "$NEXT_PUBLIC_BINDPORT_URL"'
cargo run -p bindport -- -- sh -c 'echo "$PORT"'
```

## Project Commands

```sh
cargo check --all-targets
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release --locked
```

Dashboard browser-logic tests run through `cargo test` and require Node.js from
the pinned `mise` toolchain. They use Node's built-in test runner, without npm
packages.

The same local checks are available through `mise`:

```sh
mise install --locked
mise run check
mise run ci
mise run release-smoke
mise run dev-dashboard
```

## Configuration Examples

Starter config examples live in [examples/config](examples/config), and a
multi-service monorepo fixture lives in [examples/monorepo](examples/monorepo):

- [`.bindport.toml`](examples/config/.bindport.toml)
- [`.bindport.json`](examples/config/.bindport.json)
- [`.bindport.yaml`](examples/config/.bindport.yaml)
- [monorepo `.bindport.toml`](examples/monorepo/.bindport.toml)

TOML is the reference format. When equivalent config files exist, discovery
prefers TOML, then JSON, then YAML. BindPort walks upward from the current
directory and uses the first project config it finds. A matching
`.bindport.local.*` or `bindport.local.*` file in the same directory can provide
machine-local overrides and should stay untracked. If no project config exists,
it falls back to the
optional user config at
`$XDG_CONFIG_HOME/bindport/config.toml`, or `~/.config/bindport/config.toml`
when `XDG_CONFIG_HOME` is unset. The registry database remains state at
`$XDG_STATE_HOME/bindport/registry.sqlite`, or
`~/.local/state/bindport/registry.sqlite` when `XDG_STATE_HOME` is unset.
`bindport init` creates a minimal `.bindport.toml` project config in the current
directory. `bindport init --user` creates the optional user config with default
values. Config is never required; missing config means built-in defaults are
used.
Use `bindport config explain` to inspect the discovered config file, local
override file, effective config-field sources, and the project/service identity
source for the current directory. Use `bindport config validate` to check
service names, service paths, output configuration, and hook configuration
before running a wrapped command.

The current implementation reads top-level `project`, `service`,
`default_range`, `skip_ports`, `[[services]]` entries, `[dashboard]` /
`[dashboard.auth]`, `output_defaults`, `[[outputs]]`, and `[hooks]`. Output
configuration is used by `bindport render` to write text output files from the
current registry snapshot. `bindport doctor outputs` validates output config,
target hosts, resolved output roots, template lookup, planned render paths,
ownership rows, and hook trust status without writing files. Template lookup,
listing, showing, and export are available through
`bindport templates`. Wrapped command start/exit events auto-render outputs
when `auto_render = true`;
`debounce_ms` spaces automatic renders, `on_failure = "block"` validates
required outputs before child startup, `delete_on` can remove DB-owned output
files for stopped/stale/removed routes, and CLI or dashboard cleanup triggers
removed-route output cleanup. Hooks can subscribe to the same lifecycle events,
but checked-in project config cannot enable hook execution by itself. Approve
or deny configured hooks per machine with `bindport hooks trust|deny|reset`.
Changing an output `target` supersedes its old path; the next render removes
the old file when it still matches its recorded hash and preserves and reports
a modified one.
`bindport render --diff` previews content changes against DB-owned output files
without writing files or updating registry ownership.
`bindport render --repair` reconciles DB-owned files and can adopt
content-identical planned files whose ownership row was lost.
Use `bindport render --verbose` for manual render diagnostics, or set
`BINDPORT_LOG=debug` before a wrapped command to trace automatic output
rendering and hook dispatch without printing secret environment values.
`bindport reserve [service]` allocates and holds a port without running a child
process, which is useful for compose-managed or otherwise external services.
If the exact scoped service is already active or reserved, the command reuses
that service instead of creating a second lease. `reserve` does not accept
`--env`, because it never spawns a child. `bindport port <service>` prints the
port of the exact active or reserved service in the current project scope,
including the worktree and branch when Git metadata is available. `bindport
hostname <service>` prints its effective hostname, and `bindport open <service>
--print` prints its best route or direct URL from that same scope. `bindport
release [service|port]` releases a reserved lease and marks it stopped so normal
cleanup can remove it. Dashboard defaults
are local-only (`127.0.0.1:27080`) with auth disabled; non-loopback dashboard
binds require auth and a token. Set `dashboard.register_service = true` or pass
`bindport dashboard --register-service` when you want the dashboard itself to
appear in `bindport status`. Service entries currently apply `name`, `path`,
`command`, `args`, `env`, `hostname`, `route_url`, and `health_url`. Active
services with a loopback `http://` health URL report `pending`, `healthy`, or
`failing`; non-loopback and unsupported destinations remain `unknown`. Config
`env` entries are meant for application values; execution-sensitive names such
as `PATH`, `LD_PRELOAD`, `DYLD_*`, `NODE_OPTIONS`, and `GIT_CONFIG_*` are
ignored from config and should be passed explicitly with `--env` for one-off
runs.

Identity precedence is intentionally narrow during bootstrap: the optional
service argument in `bindport run <service> -- ...` wins, then
`BINDPORT_PROJECT` / `BINDPORT_SERVICE`, then config, then inference from
package-manager workspace roots, nearest `package.json`, the git worktree path,
and command name.

For monorepos, define service paths relative to the discovered project config.
When no CLI or environment service override is provided, BindPort selects the
deepest `[[services]].path` that contains the current working directory:

```toml
project = "example"

[[services]]
name = "web"
path = "apps/web"
hostname = "{branch}.example-web.localhost"

[[services]]
name = "api"
path = "apps/api"
hostname = "{branch}.example-api.localhost"
```

Wrapped commands always receive `PORT=<assigned>`, overriding inherited `PORT`,
service `env.PORT`, and CLI `--env PORT=...` values. Conflicting values are
replaced without a warning; they do not change the assignment. Setting
`env.PORT = "{port}"` is valid but optional.

BindPort cannot force an app to honor `PORT` or override its own port flags.
Service command and argument templates can pass the assigned port as an argv
value for tools that do not read `PORT` from the environment:

```toml
[[services]]
name = "web"
path = "apps/web"
command = ["storybook", "dev"]
args = ["--port", "{port}", "--host", "0.0.0.0"]
hostname = "{branch}.{project}.localhost"
route_url = "http://{hostname}"
health_url = "{route_url}/health"
env.PORT = "{port}"
env.HOSTNAME = "0.0.0.0"
env.NEXT_PUBLIC_BINDPORT_URL = "{route_url}"
```

Run the configured command with:

```sh
bindport run web
```

Explicit child commands still override service command config:

```sh
bindport run web -- next dev
```

For one-off commands that need a CLI flag before a service command is
configured, use a shell wrapper so `$PORT` is expanded by the child shell after
BindPort assigns it:

```sh
bindport run web -- sh -c 'storybook dev --port "$PORT" --host 0.0.0.0'
```

Supported own-service placeholders are `{port}`, `{host}`, `{url}`, `{project}`,
`{service}`, `{hostname}`, `{route_url}`, `{health_url}`, `{branch}`,
`{branch_label}`, `{git_branch}`, `{worktree}`, `{worktree_label}`, and
`{worktree_hash}`. Configured service `env`, `command`, and `args` may also use
`{services.<name>.<field>}` for `port`, `host`, `url`, `hostname`, `route_url`,
and `health_url`. Run `bindport reserve --all` first when sibling addresses must
exist before startup. References use one active/reserved registry snapshot in
the current project and worktree; outside Git, the discovered project config
root supplies the shared scope. Assignment does not imply process readiness.
Use `{{` and `}}` when a template value needs literal braces, for example a
JSON-valued environment variable. Run templates are intentionally not an
expression language, so MiniJinja output filters are not available inside
single-brace placeholders. BindPort validates the expanded hostname before
using it elsewhere. Otherwise-valid ASCII DNS labels over 63 bytes receive a
deterministic hash-preserving suffix, while malformed hostnames fail before
reservation or child spawn. Derive custom route URLs from `{hostname}` to keep
the registered URL and proxy hostname aligned.
`bindport run --env NAME=VALUE`, `--hostname TEMPLATE`, `--route-url TEMPLATE`,
and `--health-url TEMPLATE` override service config for a single run, except
that `PORT` always receives the assigned port.
`BINDPORT_HOSTNAME`, `BINDPORT_ROUTE_URL`, and
`BINDPORT_HEALTH_URL` can also override the matching service config values for
wrapper scripts.

For services started by another tool, reserve a BindPort port without wrapping a
process:

```sh
bindport reserve web
bindport port web
bindport hostname web
bindport open web --print
bindport release web
```

## Registry Cleanup

Export the registry for local debug or backup workflows:

```sh
bindport registry export
```

The export is JSON-only and includes raw lease, run, output ownership, and
output render scheduling rows. It is more complete than `status --json` and is
intended for troubleshooting, bug reports, and local backups.
The export can contain sensitive local data, including full command lines that
may include tokens or passwords passed as arguments, plus filesystem paths.
Review and redact it before sharing in a bug report.

Stopped and stale entries can be removed from the local registry with:

```sh
bindport clean --dry-run
bindport clean
```

`bindport clean` removes stopped and stale entries by default. Stale entries
require confirmation before deletion; pass `--yes` for reviewed noninteractive
cleanup. Use `--stopped` or `--stale` to scope cleanup, and `--json` for
machine-readable counts. Active services are not removed. Destructive
`clean --json` may be contaminated by approved hook stdout.
`clean --dry-run --json` executes no hooks and is the safe parse-only preview.

## Documentation

- [Adoption Setup](docs/getting-started/adoption.md): what to commit, what to ignore,
  no-proxy setup, framework examples, and agent guidance for project adoption.
- [Install BindPort](docs/getting-started/install.md): npm, Cargo, cargo-binstall, Homebrew,
  mise/ubi, and direct GitHub Release install paths.
- [Config](docs/daily-use/configuration.md): config discovery, precedence, service entries,
  local overrides, validation, and supported placeholders.
- [Dashboard](docs/integrations/dashboard.md): local service dashboard, status API, scoped
  registry cleanup actions, service-style controls, configurable bind/auth
  options, dev modes, and security posture.
- [CLI Stability](docs/reference/cli-stability.md): v1-candidate command and flag
  names, exact exit behavior, machine-output guarantees, and agent-safe lookup.
- [Status](docs/operations/status.md): stable `status --json` schema 1.0,
  grouped service listing, registry export, service URL selection, and
  agent-oriented lookup guidance.
- [Registry Migrations](docs/reference/registry-migrations.md): supported
  historical schemas, atomic upgrades, lease preservation, and backup policy.
- [Templates](docs/integrations/templates.md): output template lookup, built-in
  proxy/env outputs, custom templates, render lifecycle, and troubleshooting.
- [Proxy Outputs](docs/integrations/proxy-outputs.md): Traefik, Caddy, nginx,
  and HAProxy file outputs, Docker/Rancher target hosts, and no-proxy usage.
- [Optional Output Patterns](docs/integrations/optional-output-patterns.md):
  custom output boundaries, TCP alias candidates, Kubernetes/IngressRoute
  manifests, container workflows, and JSON bridge patterns.
- [Monorepos](docs/daily-use/monorepos.md): root config, path-scoped services, workspace
  inference, local overrides, and output examples for multi-package repos.
- [Security and Privacy](docs/operations/security.md): trust boundaries, local data,
  network/subprocess behavior, dashboard controls, outputs, and hooks.
- [Platform and MSRV Support](docs/reference/platform-support.md): Rust 1.98.0 policy,
  supported operating systems, package targets, filesystem paths, process
  behavior, and verification gates.
- [Release](docs/project/release.md): local staged release smoke, deferred live-channel
  acceptance, release prep automation, GitHub artifacts, and Cargo/npm packaging.
- [Changelog](CHANGELOG.md): generated release notes from Conventional Commits.

## License

BindPort is licensed under the MIT License. See [LICENSE](./LICENSE).

## Commit Messages

Use Conventional Commit-style subjects:

```text
<type>: <imperative summary>
```

Common prefixes:

- `docs`: documentation and repo guidance
- `feat`: user-facing features
- `fix`: bug fixes
- `ci`: CI and release automation
- `build`: build system, packaging, and dependency tooling
- `deps`: dependency updates
- `test`: tests and test infrastructure
- `refactor`: behavior-preserving code changes
