const test = require("node:test");
const assert = require("node:assert/strict");
const { Controller } = require("../dist/controller");

const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const document = (uri, version, text) => ({ uri, version, text });

function harness() {
  const started = [];
  const published = [];
  const errors = [];
  let clears = 0;
  const host = {
    start(text) {
      let resolve, reject;
      const result = new Promise((yes, no) => { resolve = yes; reject = no; });
      const check = { text, result, resolve, reject, cancelled: false, cancel() { this.cancelled = true; } };
      started.push(check);
      return check;
    },
    publish: (doc, diagnostics) => published.push({ doc, diagnostics }),
    clear: () => { clears++; },
    error: (error) => errors.push(error),
    recovered: () => {},
  };
  return { controller: new Controller(host), started, published, errors, clears: () => clears };
}

test("checks immediately and debounces the latest unsaved text for 300 ms", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const h = harness();
  h.controller.activate(document("a", 1, "saved"));
  assert.equal(h.started[0].text, "saved");
  h.controller.change(document("a", 2, "first edit"));
  t.mock.timers.tick(180);
  h.controller.change(document("a", 3, "latest edit"));
  t.mock.timers.tick(299);
  assert.equal(h.started.length, 1);
  t.mock.timers.tick(1);
  assert.equal(h.started.length, 2);
  assert.equal(h.started[1].text, "latest edit");
  h.started[1].resolve([{ code: "E006" }]);
  await Promise.resolve();
  assert.equal(h.published[0].doc.version, 3);
  h.controller.dispose();
});

test("ignores stale results and errors after switching and clears on deactivation", async () => {
  const h = harness();
  h.controller.activate(document("a", 1, "first"));
  h.controller.activate(document("b", 1, "second"));
  assert.equal(h.started[0].cancelled, true);
  h.started[0].resolve([{ code: "stale" }]);
  await Promise.resolve();
  assert.equal(h.published.length, 0);
  h.started[1].reject(new Error("broken executable"));
  await Promise.resolve();
  assert.equal(h.errors.length, 1);
  h.controller.activate(undefined);
  h.controller.change(document("b", 2, "ignored"));
  await delay(320);
  assert.equal(h.started.length, 2);
  assert.ok(h.clears() >= 3);
  h.controller.dispose();
});

test("cancels a pending check when switching editors", async () => {
  const h = harness();
  h.controller.activate(document("a", 1, "a"));
  h.controller.change(document("a", 2, "edited"));
  h.controller.activate(document("b", 1, "b"));
  await delay(320);
  assert.deepEqual(h.started.map((check) => check.text), ["a", "b"]);
  h.controller.dispose();
});
