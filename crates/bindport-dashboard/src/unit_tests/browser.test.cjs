// SPDX-License-Identifier: MIT

const assert = require("node:assert/strict");
const test = require("node:test");
const { dashboard, response, snapshot, flush } = require("./browser_support.cjs");

async function showSnapshot(app, value = snapshot()) {
  app.requests.at(-1).resolve(response(value));
  await flush();
}

async function lockAndRejectAccess(app) {
  app.lock();
  assert.equal(app.requests.at(-1).options.headers.Authorization, undefined);
  app.requests.at(-1).resolve(response(null, 401));
  await flush();
}

function assertLocked(app) {
  assert.equal(app.elements.get("auth-panel").hidden, false);
  assert.equal(app.elements.get("content").textContent, "Enter the dashboard token to view registry data.");
  assert.equal(app.run("lastSnapshot"), null);
  assert.equal(app.elements.get("generated-at").textContent, "Dashboard token required");
  assert.equal(app.storage.has("bindport.dashboard.token"), false);
  assert.equal(app.timers.size, 1);
}

for (const phase of ["fetch", "json"]) {
  for (const outcome of ["success", "error"]) {
    test(`Lock ignores old status ${outcome} during ${phase}`, async () => {
      const app = dashboard();
      const pending = phase === "fetch" ? app.requests[0] : Promise.withResolvers();
      if (phase === "json") {
        app.requests[0].resolve({ ok: true, json: () => pending.promise });
        await flush();
      }
      await lockAndRejectAccess(app);
      if (outcome === "error") pending.reject(new Error("private-error"));
      else pending.resolve(phase === "fetch" ? response(snapshot()) : snapshot());
      await flush();
      assertLocked(app);
      app.elements.get("service-search").dispatch("input");
      assertLocked(app);
    });
  }
}

test("Lock immediately clears existing data and action metadata", async () => {
  const app = dashboard();
  await showSnapshot(app);
  app.run('setActionStatus("private-error", true)');
  app.lock();
  assert.equal(app.run("lastSnapshot"), null);
  assert.equal(app.run("lastRefreshAt"), null);
  assert.equal(app.elements.get("content").textContent, "Checking dashboard access...");
  assert.equal(app.elements.get("generated-at").textContent, "Checking dashboard access...");
  assert.equal(app.elements.get("action-status").hidden, true);
  assert.equal(app.timers.size, 0);
});

test("replacing credentials immediately clears the previous snapshot", async () => {
  const app = dashboard();
  await showSnapshot(app);
  app.run('setActionStatus("private-error", true)');
  app.login("replacement-token");
  assert.equal(app.run("lastSnapshot"), null);
  assert.equal(app.run("lastRefreshAt"), null);
  assert.equal(app.elements.get("content").textContent, "Checking dashboard access...");
  assert.equal(app.elements.get("action-status").hidden, true);
  app.requests.at(-1).resolve(response(null, 401));
  await flush();
  app.elements.get("service-search").dispatch("input");
  assert.equal(app.elements.get("content").textContent, "Enter the dashboard token to view registry data.");
});

for (const status of [200, 401]) {
  test(`old status ${status} cannot overwrite a replacement token session`, async () => {
    const app = dashboard();
    const oldRequest = app.requests[0];
    app.login("replacement-token");
    assert.equal(app.requests[1].options.headers.Authorization, "Bearer replacement-token");
    await showSnapshot(app, snapshot("replacement-project"));
    oldRequest.resolve(response(snapshot("old-project"), status));
    await flush();
    assert.equal(app.elements.get("auth-panel").hidden, true);
    assert.match(app.elements.get("content").innerHTML, /replacement-project/);
    assert.doesNotMatch(app.elements.get("content").innerHTML, /old-project/);
    assert.equal(app.timers.size, 1);
  });
}

test("Lock and re-login with the same token still invalidate old requests", async () => {
  const app = dashboard();
  const oldRequest = app.requests[0];
  await lockAndRejectAccess(app);
  app.login("test-token");
  await showSnapshot(app, snapshot("new-session"));
  oldRequest.resolve(response(snapshot("old-session")));
  await flush();
  assert.match(app.elements.get("content").innerHTML, /new-session/);
  assert.equal(app.timers.size, 1);
});

for (const phase of ["fetch", "json"]) {
  for (const outcome of ["success", "error"]) {
    test(`Lock ignores old cleanup ${outcome} during ${phase}`, async () => {
      const app = dashboard();
      await showSnapshot(app);
      const cleaning = app.clean("stopped");
      assert.equal(app.requests[1].options.method, "POST");
      assert.equal(app.requests[1].options.headers["X-BindPort-Dashboard-Action"], "clean");
      assert.equal(app.requests[1].options.headers.Authorization, "Bearer test-token");
      const pending = phase === "fetch" ? app.requests[1] : Promise.withResolvers();
      if (phase === "json") {
        app.requests[1].resolve({ ok: true, json: () => pending.promise });
        await flush();
      }
      await lockAndRejectAccess(app);
      if (outcome === "error") pending.reject(new Error("private-cleanup-error"));
      else pending.resolve(phase === "fetch" ? response({ leases: 7 }) : { leases: 7 });
      await flush();
      assert.equal(app.requests.length, 3, "old cleanup must not start another refresh");
      await cleaning;
      assertLocked(app);
      assert.equal(app.elements.get("action-status").hidden, true);
    });
  }
}

for (const state of ["stopped", "stale"]) {
  test(`cleanup confirms all ${state} entries, not the visible service count`, async () => {
    const app = dashboard();
    const data = snapshot("shown-service", state);
    data.services.push(...snapshot("hidden-service", state).services);
    await showSnapshot(app, data);
    app.elements.get("service-search").value = "shown-service";
    app.elements.get("service-search").dispatch("input");
    assert.doesNotMatch(app.elements.get("content").innerHTML, /hidden-service/);
    const cleaning = app.clean(state);
    assert.deepEqual(app.confirmations, [
      `Remove all ${state} registry entries, including entries hidden by filters?`
    ]);
    assert.equal(app.requests[1].url, `/api/clean/${state}`);
    app.requests[1].resolve(response({ leases: 7, runs: 9 }));
    await flush();
    assert.equal(app.elements.get("action-status").textContent, "Removed 7 registry entries");
    await showSnapshot(app, { services: [] });
    await cleaning;
    assert.equal(app.elements.get("content").textContent, "No BindPort runs recorded yet.");
  });
}

test("cancelled or empty cleanup does not send a request", async () => {
  const app = dashboard();
  await showSnapshot(app, { services: [] });
  await app.clean("stopped");
  assert.equal(app.confirmations.length, 0);
  app.run("refreshStatus()");
  await showSnapshot(app);
  app.run("window.confirm = () => false");
  await app.clean("stopped");
  assert.equal(app.requests.length, 2);
  assert.equal(app.requests.every((request) => request.url === "/api/status"), true);
});

test("current-session cleanup authentication errors remain visible", async () => {
  const app = dashboard();
  await showSnapshot(app);
  const cleaning = app.clean("stopped");
  app.requests[1].resolve(response(null, 401));
  await cleaning;
  assert.equal(app.elements.get("auth-panel").hidden, false);
  assert.equal(app.elements.get("action-status").hidden, false);
  assert.equal(app.elements.get("action-status").textContent, "clean failed with status 401");
});

test("current-session status errors remain visible and polling resumes", async () => {
  const app = dashboard("");
  app.requests[0].reject(new Error("offline"));
  await flush();
  assert.match(app.elements.get("content").textContent, /offline/);
  assert.equal(app.timers.size, 1);
  const [id, timer] = app.timers.entries().next().value;
  app.timers.delete(id);
  timer.callback();
  await showSnapshot(app);
  assert.match(app.elements.get("content").innerHTML, /private-project/);
  assert.equal(app.elements.get("auth-panel").hidden, true);
  assert.equal(app.timers.size, 1);
});
