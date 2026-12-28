# Running Services

BindPort can run a command passed on the CLI or a service command declared in
config. Shared projects should prefer configured services so scripts, route
metadata, health checks, outputs, and hooks all agree on the same identity.

The goal is not just to launch a process. The goal is to launch it in a way
that every other local tool can understand: the registry knows the service, the
dashboard can show it, `open` can find it, templates can render it, hooks can
react to it, and agents can inspect it.

## One-Off Commands

Put the child command after `--`:

```sh
bindport -- npm run dev
```

The child receives:

- `PORT`: the assigned port.
- inherited stdio.
- inherited parent environment, except values overridden by service config,
  `--env`, or BindPort's assigned `PORT`.

The assigned `PORT` always wins over inherited `PORT`, service `env.PORT`, and
CLI `--env PORT=...`. Conflicting values are replaced without a warning or a
conflict error, not used to select a different port. `env.PORT = "{port}"` is
valid but optional. For example, if BindPort assigns 29123, `--env PORT=3000`
still gives the child `PORT=29123`, matching the registry.

Use a shell only when shell expansion is intentional:

```sh
bindport -- sh -c 'storybook dev --port "$PORT" --host 0.0.0.0'
```

For tools that accept structured args, prefer config `command` and `args`
instead of shell wrappers.

One-off commands are useful for experiments, but they are intentionally less
expressive than configured services. They do not document the expected service
path, route URL, health URL, generated outputs, or framework-specific args for
the rest of the team.

## Configured Services

Example:

```toml
project = "example"

[[services]]
name = "web"
path = "apps/web"
command = ["storybook", "dev"]
args = ["--port", "{port}", "--host", "0.0.0.0"]
hostname = "{branch}.example-web.localhost"
route_url = "http://{hostname}"
health_url = "{route_url}/health"
env.PORT = "{port}"
env.NEXT_PUBLIC_BINDPORT_URL = "{route_url}"
```

Run it with:

```sh
bindport run web
```

BindPort resolves the service `path` relative to the discovered config and uses
that directory as the child working directory. A missing path or a path that is
not a directory fails before the child starts. The actual child directory is
stored in the registry and becomes available to status, dashboard, templates,
hooks, and `bindport open`.

For configured paths, BindPort prepends each existing `node_modules/.bin`
directory from the service directory upward. The nearest directory wins, and
the ambient `PATH` follows the local entries. Lookup stops at the nearest
package-workspace root inside the configured project, or at the project config
directory when no nested workspace is detected. Services without `path` keep
the invoker's working directory and ambient executable lookup unchanged.

Configured services are the main team workflow. Once a service is in config,
developers and agents can use the same command:

```sh
bindport run web
```

That command becomes the stable contract even if the framework command, route
hostname pattern, health URL, or output behavior changes later.

## CLI Overrides

Use CLI overrides for local experiments or scripts that need to avoid editing
shared config:

```sh
bindport run web \
  --hostname '{branch}.example-web.localhost' \
  --route-url 'http://{hostname}' \
  --health-url '{route_url}/health' \
  -- npm run dev
```

Use `--env NAME=VALUE` for one-off application env values:

```sh
bindport run web --env NEXT_PUBLIC_BINDPORT_URL='{route_url}'
```

Config cannot set execution-sensitive names such as `PATH`, `LD_PRELOAD`,
`DYLD_*`, `NODE_OPTIONS`, or `GIT_CONFIG_*`. Pass those explicitly only when a
reviewed one-off command needs them.

## Sibling Service Addresses

Use `reserve --all` when configured services need each other's addresses before
startup:

```toml
[[services]]
name = "web"
env.NEXT_PUBLIC_API_URL = "{services.api.route_url}"
args = ["--api-port", "{services.api.port}"]

[[services]]
name = "api"
hostname = "{branch}.example-api.localhost"
health_url = "{route_url}/health"
```

```sh
bindport reserve --all
bindport run web
bindport run api
```

Before inserting new batch reservations, BindPort preflights auto-render outputs
with `on_failure = "block"` against existing routes plus all planned reserved
routes. A preflight failure inserts no new reservations and does not render
outputs or run hooks for the batch. Existing stale-lease reconciliation and
range-pressure pruning can still happen first.

If every service is already active or reserved, `reserve --all` reuses it without
output preflight, auto-rendering, or start hooks. A batch that creates reservations
emits one start event, even when it also reuses existing services. Use
`bindport render` to apply output changes when no new reservation is needed.

The exact syntax is `{services.<name>.<field>}`. Allowed fields are `port`,
`host`, `url`, `hostname`, `route_url`, and `health_url`, and the syntax is
available only in configured service `env`, `command`, and `args`. Lookup uses
one startup snapshot of active or reserved services in the current project and
exact worktree. Missing, stopped, stale, ambiguous, or unavailable configured
metadata fails before output preflight, hooks, or child spawn.

`port` is decimal; `url` is the direct `http://<host>:<port>` URL. `hostname` and
`health_url` are configured metadata, while `route_url` follows BindPort's
configured/hostname/direct fallback. Registry changes never update a running
child's argv or environment.

Port assignment is not readiness. BindPort does not start, order, supervise,
wait for, or health-check dependency graphs; applications still own retries and
readiness behavior.

## Framework Port Flags

Some frameworks honor `PORT`; others require a CLI flag. BindPort cannot force
an app to use its assigned port or rewrite an explicit application port flag.
Use `{port}` in configured arguments, or expand `$PORT` in a child shell, rather
than hardcoding a port.

Next.js:

```toml
[[services]]
name = "next"
path = "apps/web"
command = ["next", "dev"]
args = ["--hostname", "0.0.0.0", "--port", "{port}"]
```

Vite:

```toml
[[services]]
name = "vite"
path = "apps/web"
command = ["vite"]
args = ["--host", "0.0.0.0", "--port", "{port}", "--strictPort"]
```

Storybook:

```toml
[[services]]
name = "storybook"
path = "apps/web"
command = ["storybook", "dev"]
args = ["--host", "0.0.0.0", "--port", "{port}"]
```

FastAPI with Uvicorn:

```toml
[[services]]
name = "api"
path = "services/api"
command = ["uvicorn", "example.main:app"]
args = ["--host", "0.0.0.0", "--port", "{port}"]
```

## Environment Bridging

Use service `env` for values the app needs at runtime:

```toml
env.PORT = "{port}"
env.HOSTNAME = "0.0.0.0"
env.NEXT_PUBLIC_BINDPORT_URL = "{route_url}"
env.BINDPORT_SERVICE = "{service}"
```

Use output templates for files that tools reread after startup, such as
`.env.local`. Startup-critical values should still be passed through service
`command`, `args`, `env`, or one-off `--env`. If the consumer is a proxy,
forwarder, local cluster, or another file-watching tool, keep the run command
focused on starting the service and use an owned output template for the
consumer-facing file. See
[Optional Output Patterns](../integrations/optional-output-patterns.md) for
examples and boundaries.

## Signals And Exit Codes

On Unix platforms, BindPort forwards SIGINT and SIGTERM to the wrapped child
and returns normal child exit codes unchanged. Unix signal termination is
reported as `128 + signal`; BindPort-owned failures use `1`, which is not
reserved from children. This lets package scripts and CI jobs
treat BindPort as a transparent wrapper around the dev command.

## Probe Window

BindPort probes a port, releases the probe listener, then starts the child.
Another process can still claim the port before the child binds. BindPort
makes up to three retries after the initial attempt when the child fails
immediately and the assigned port is then occupied.
