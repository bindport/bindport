async function cleanRegistryEntries(state, button) {
  const count = stateCount(state);
  const label = stateLabel(state);
  if (count === 0 || !window.confirm(`Remove all ${label} registry entries, including entries hidden by filters?`)) {
    return;
  }

  const generation = dashboardGeneration;
  const previous = {
    html: button.innerHTML,
    label: button.getAttribute("aria-label"),
    title: button.getAttribute("title")
  };
  button.disabled = true;
  setActionStatus("");

  try {
    const headers = {
      [CLEAN_ACTION_HEADER]: "clean"
    };
    if (dashboardToken) {
      headers.Authorization = `Bearer ${dashboardToken}`;
    }
    const response = await fetch(`/api/clean/${state}`, {
      cache: "no-store",
      headers,
      method: "POST"
    });
    if (generation !== dashboardGeneration) return;
    if (!response.ok) {
      const error = new Error(`clean failed with status ${response.status}`);
      error.status = response.status;
      throw error;
    }

    const result = await response.json();
    if (generation !== dashboardGeneration) return;
    button.innerHTML = ICONS.check;
    setActionStatus(`Removed ${result.leases} registry entries`);
    await refreshStatus();
  } catch (error) {
    if (generation !== dashboardGeneration) return;
    if (error.status === 401) {
      authPanel.hidden = false;
    }
    button.innerHTML = ICONS.alert;
    setActionStatus(error.message, true);
  } finally {
    if (generation === dashboardGeneration) resetCopyButton(button, previous);
  }
}

async function refreshStatus() {
  const generation = dashboardGeneration;
  if (refreshTimer) {
    window.clearTimeout(refreshTimer);
    refreshTimer = null;
  }

  try {
    const headers = {};
    if (dashboardToken) {
      headers.Authorization = `Bearer ${dashboardToken}`;
    }
    const response = await fetch("/api/status", {
      cache: "no-store",
      headers
    });
    if (generation !== dashboardGeneration) return;
    if (!response.ok) {
      const error = new Error(`status ${response.status}`);
      error.status = response.status;
      throw error;
    }

    const snapshot = await response.json();
    if (generation !== dashboardGeneration) return;
    lastSnapshot = snapshot;
    lastRefreshAt = new Date();
    render(snapshot);
  } catch (error) {
    if (generation === dashboardGeneration) renderRefreshError(error);
  } finally {
    if (generation === dashboardGeneration) {
      refreshTimer = window.setTimeout(refreshStatus, REFRESH_INTERVAL_MS);
    }
  }
}
