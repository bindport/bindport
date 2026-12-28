# Health and Troubleshooting

Use this page when a service does not appear where expected, a URL does not
open, output files are missing, or hooks are not running.

For registry schema/open failures, preserve the database and follow the
[Registry Migration Policy](../reference/registry-migrations.md); do not delete
active or reserved state as a first recovery step.

## Start With Doctor

Run:

```sh
bindport doctor
```

`doctor` reports:

- discovered config and registry paths.
- effective project/service identity.
- effective hostname validation and any DNS label shortening.
- active registry ports.
- obvious registry/listener conflicts.
- unknown OS listener conflicts.
- the next candidate port.

For output issues:

```sh
bindport doctor outputs
```

That checks output config, template lookup, planned file paths, ownership
rules, and hook trust status without writing files.

For render execution details, run manual renders with:

```sh
bindport render --verbose
```

For automatic render details from `bindport run`, `clean`, or dashboard cleanup,
set:

```sh
BINDPORT_LOG=debug bindport run web
```

Debug logs go to stderr and include render events, selected outputs, template
sources, output roots, ownership row counts, lifecycle removals, and hook
dispatch decisions. They do not print child environment values or hook context
payloads.

## Config Issues

Check discovery and precedence:

```sh
bindport config explain
```

Validate structure:

```sh
bindport config validate
```

Common problems:

- Running from a directory outside the intended project config tree.
- A local override in `.bindport.local.*` changing host, port range, outputs, or
  dashboard settings.
- Duplicate service names.
- A service `path` that does not exist or escapes the config root.
- YAML anchors or aliases in a YAML config file.

## Port Issues

If the selected port is unexpected:

1. Check `default_range` and `skip_ports`.
2. Run `bindport status --json` and look for active or reserved entries.
3. Run `bindport doctor` to see the next candidate and listener conflicts.
4. Check whether another process claimed the port after BindPort's probe.

BindPort makes up to three retries after the initial attempt when a child fails
immediately and the assigned port is then occupied, but it cannot prevent every
external race.

## URL Issues

`bindport open` uses `route_url` when configured and direct `url` otherwise:

```sh
bindport open web --print
```

A named service is selected in the current project and worktree, including
reserved services. Use `bindport hostname web` when a script needs only the
effective hostname. `--registry-wide` opts into cross-worktree and cross-project
selection and fails with a detailed match list when ambiguity remains. If the
printed URL is wrong, check:

- service `hostname`, `route_url`, and `health_url`.
- CLI overrides such as `--hostname` or `--route-url`.
- environment overrides such as `BINDPORT_ROUTE_URL`.
- warnings from `config validate`, `doctor`, `reserve`, or `run` that show an
  overlong DNS label and its hash-shortened replacement.
- whether a custom `route_url` derives its host from `{hostname}`; expanding the
  branch independently can make it disagree with the normalized proxy host.
- whether the external proxy is watching the generated output directory.

## Health Issues

Active loopback `http://` health URLs can report:

- `pending`: still within startup grace.
- `healthy`: 2xx or 3xx response.
- `failing`: probe failed.
- `unknown`: no supported local health URL is configured.

Non-loopback and unsupported destinations remain `unknown`. BindPort does not
use DNS for `localhost` or `*.localhost`; those names are treated as local
targets.

## Dashboard Issues

Foreground serve:

```sh
bindport dashboard serve
```

Background service state:

```sh
bindport dashboard status
bindport dashboard stop
```

Remote dev boxes must enable auth before binding to a non-loopback address:

```sh
BINDPORT_DASHBOARD_TOKEN="change-me" \
  bindport dashboard serve --host 0.0.0.0 --auth required
```

If a background dashboard fails to start, check `dashboard.log` in the BindPort
state directory.

## Output Issues

Preview before writing:

```sh
bindport render --dry-run
```

Preview content changes against DB-owned files:

```sh
bindport render --diff
```

Repair DB-owned output files:

```sh
bindport render --repair
```

Common causes:

- Template name does not match project, global, or built-in lookup.
- Output `target_host` includes a URL, path, port, whitespace, or an
  unspecified bind address such as `0.0.0.0`.
- Output `root` is not relative to the config file.
- Output `target` escapes the output root.
- Existing file is unowned or externally modified.
- A changed output `target` left an externally modified file at the old path.
  Restore its recorded content or delete it, then render again.
- Foreign or stale ownership rows belong to another output root or worktree and
  are shown for diagnosis without blocking current-scope rendering.
- `outside_output_root` means a stale ownership row pointed at a generated file
  outside the current output root; rerun `bindport render --repair` or render
  again from the intended worktree.
- Required route metadata is missing, such as `hostname`.

For custom optional outputs such as TCP forwarder config, Kubernetes manifests,
or container helper input, separate BindPort failures from consumer failures:

- If `bindport render --dry-run` fails, fix the BindPort config or template.
- If `bindport render --diff` looks right but the external tool does nothing,
  check whether that tool is watching the generated directory.
- If a hook should reload or apply the generated file, check
  `bindport hooks status` and confirm the hook is approved, unchanged, and
  subscribed to `output_rendered`.
- If a proxy or local cluster cannot reach the service, check the target host
  from that tool's network namespace, not only from the host shell.
- If manifests or configs need namespaces, gateway addresses, socket paths, or
  reload modes, keep those in local output vars or reviewed local scripts.

See [Optional Output Patterns](../integrations/optional-output-patterns.md) for
the supported boundary between BindPort-owned files and external tools.

## Hook Issues

Inspect trust:

```sh
bindport hooks status
```

Hooks do not run until trusted. If a hook or local target file changes, the
trust state becomes changed and the hook must be reviewed again.

Relative hook paths and the hook working directory are based on the discovered
BindPort config directory. In a monorepo with a root `.bindport.toml`, use
root-relative hook paths such as `./ops/localhost/reload-proxy.sh` even when
the service command is launched from `apps/web`.

Hook processes receive a minimal environment. They do not inherit `HOME`,
`KUBECONFIG`, cloud credentials, or other parent environment values unless the
hook sets them itself. If a trusted hook appears to run but external tools fail,
check the hook script's environment setup and the warning printed by
`bindport run` or `bindport render`.

## Cleanup Issues

Preview cleanup:

```sh
bindport clean --dry-run
```

Stale cleanup requires confirmation:

```sh
bindport clean --stale --yes
```

Cleanup never removes active or reserved services.
