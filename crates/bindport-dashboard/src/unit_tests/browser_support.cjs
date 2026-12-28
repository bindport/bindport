// SPDX-License-Identifier: MIT

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

function element() {
  const listeners = new Map();
  const attributes = new Map();
  let contents = "";
  return {
    hidden: true,
    disabled: false,
    value: "",
    className: "",
    dataset: {},
    get innerHTML() { return contents; },
    set innerHTML(value) { contents = value; },
    get textContent() { return contents; },
    set textContent(value) { contents = value; },
    setAttribute(name, value) { attributes.set(name, value); },
    getAttribute(name) { return attributes.get(name) ?? null; },
    removeAttribute(name) { attributes.delete(name); },
    addEventListener(name, listener) { listeners.set(name, listener); },
    dispatch(name, event = {}) { return listeners.get(name)?.(event); }
  };
}

function dashboard(token = "test-token") {
  const elements = new Map();
  const storage = new Map(token ? [["bindport.dashboard.token", token]] : []);
  const requests = [];
  const timers = new Map();
  const confirmations = [];
  let nextTimer = 0;
  const document = {
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, element());
      return elements.get(id);
    },
    querySelectorAll() { return []; }
  };
  const context = vm.createContext({
    document,
    URL,
    sessionStorage: {
      getItem(key) { return storage.get(key) ?? null; },
      setItem(key, value) { storage.set(key, value); },
      removeItem(key) { storage.delete(key); }
    },
    window: {
      setTimeout(callback, delay) {
        const id = ++nextTimer;
        timers.set(id, { callback, delay });
        return id;
      },
      clearTimeout(id) { timers.delete(id); },
      confirm(message) { confirmations.push(message); return true; }
    },
    fetch(url, options) {
      const pending = Promise.withResolvers();
      requests.push({ url, options, ...pending });
      return pending.promise;
    }
  });
  const staticDir = path.resolve(__dirname, "../../static");
  const html = fs.readFileSync(path.join(staticDir, "index.html"), "utf8");
  for (const match of html.matchAll(/<script src="\/assets\/([^"]+)"[^>]*><\/script>/g)) {
    vm.runInContext(fs.readFileSync(path.join(staticDir, match[1]), "utf8"), context, {
      filename: match[1],
      timeout: 1000
    });
  }
  return {
    elements, storage, requests, timers, confirmations,
    run(source) { return vm.runInContext(source, context, { timeout: 1000 }); },
    lock() { document.getElementById("token-logout").dispatch("click"); },
    login(value) {
      document.getElementById("auth-token").value = value;
      document.getElementById("auth-form").dispatch("submit", { preventDefault() {} });
    },
    clean(state) {
      const button = element();
      button.dataset.cleanState = state;
      const target = { closest(selector) { return selector === "[data-clean-state]" ? button : null; } };
      return document.getElementById("content").dispatch("click", { target });
    }
  };
}

function response(value, status = 200) {
  return { ok: status === 200, status, json: async () => value };
}

function snapshot(project = "private-project", state = "stopped") {
  return {
    generated_at: "private-timestamp",
    services: [{ project, service: "web", state, port: 12345, command: "private-command" }]
  };
}

const flush = () => new Promise(setImmediate);

module.exports = { dashboard, response, snapshot, flush };
