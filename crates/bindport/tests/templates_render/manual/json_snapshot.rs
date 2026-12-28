// SPDX-License-Identifier: MIT

use crate::support::*;

#[test]
fn render_builtin_json_snapshot_template_writes_route_snapshot() {
    let registry_path = temp_registry_path("render-json-snapshot-registry");
    let root = temp_test_dir("render-json-snapshot-root");
    let (mut port_guards, range_start, range_end) = guarded_port_range();
    port_guards.truncate(1);
    fs::write(
        root.join(".bindport.toml"),
        format!(
            "project = \"render-json-snapshot\"\ndefault_range = \"{range_start}-{range_end}\"\nskip_ports = []\n[[services]]\nname = \"web\"\nhostname = \"json.localhost\"\n[[outputs]]\nname = \"routes-json\"\ntemplate = \"bindport-json-snapshot\"\nroot = \".bindport/generated\"\ntarget = \"routes.json\"\nauto_render = false\n"
        ),
    )
    .expect("write render config");

    let mut bindport = bindport_with_registry(&registry_path)
        .current_dir(&root)
        .args(["run", "web", "--", "sh", "-c", "sleep 5"])
        .spawn()
        .expect("spawn bindport");
    wait_for_open_url(
        &registry_path,
        &root,
        &["open", "web", "--print"],
        Duration::from_secs(5),
    );

    let snapshot = Registry::open(&registry_path)
        .expect("registry")
        .status_snapshot()
        .expect("status");
    assert_eq!(snapshot.services.len(), 1);
    let port = snapshot.services[0].port;
    assert!((range_start + 1..=range_end).contains(&port));

    let render = bindport_with_registry(&registry_path)
        .current_dir(&root)
        .args(["render", "routes-json"])
        .output()
        .expect("render output");

    assert!(
        render.status.success(),
        "render failed: {}",
        String::from_utf8_lossy(&render.stderr)
    );

    let contents =
        fs::read_to_string(root.join(".bindport/generated/routes.json")).expect("json output");
    let document = serde_json::from_str::<Value>(&contents).expect("json output");

    assert_eq!(document["snapshot"]["route_count"], 1);
    assert_eq!(document["routes"][0]["service"], "web");
    assert_eq!(document["routes"][0]["hostname"], "json.localhost");
    assert_eq!(
        document["routes"][0]["target_url"],
        format!("http://127.0.0.1:{port}")
    );

    let status = wait_for_child(&mut bindport, Duration::from_secs(8)).expect("bindport exits");
    assert!(status.success());
}
