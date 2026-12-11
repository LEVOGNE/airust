const assert = require('node:assert/strict');
const { test } = require('node:test');
const { Api, TerminalView } = require('../src/web/static/app.js');

const origin = 'http://localhost:7070';
const valid = 'Az_0-'.repeat(7);
const denied = () => new Response('Request rejected by server access policy', { status: 401 });
const status = () => Response.json({ agent: 'test', examples: 1 });

Object.defineProperties(globalThis, {
  location: { value: new URL(origin) },
  navigator: { value: { onLine: true }, configurable: true },
});

class Element {
  constructor() {
    this.attributes = {};
    this.children = [];
    this.events = {};
    this.value = '';
  }

  setAttribute(name, value) {
    this.attributes[name] = value;
    if (name === 'hidden') this.hidden = true;
  }
  append(child) { this.children.push(child); }
  addEventListener(name, callback) { this.events[name] = callback; }
  focus() {}
}

globalThis.document = {
  createElement: () => new Element(),
  createTextNode: (text) => text,
  cookie: 'csrf=test-csrf',
};
const forbidden = () => assert.fail('authentication must not use storage, history, the shell or the log');
for (const name of ['localStorage', 'sessionStorage', 'history']) {
  Object.defineProperty(globalThis, name, { get: forbidden, configurable: true });
}

function terminal() {
  const api = new Api();
  const view = new TerminalView({ api });
  view.commandForm = { hidden: false };
  view.commandInput = { focus() {} };
  view.shell = { execute: forbidden };
  view.screen = { write: forbidden };
  view.buildTokenPrompt();
  api.onUnauthorized = () => view.showTokenPrompt();
  return { api, view };
}

test('open terminal probes status exactly once without a token or a write', async (t) => {
  const { view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(url, origin + '/api/status');
    assert.equal(options.method, 'GET');
    assert.equal(options.body, undefined);
    assert.equal(options.headers.Authorization, undefined);
    return status();
  });
  await view.checkAccess();
  assert.equal(fetch.mock.callCount(), 1);
  assert.equal(view.tokenForm.hidden, true);
  assert.equal(view.commandForm.hidden, false);
});

test('plaintext 401 opens one masked input, cancellation clears it and a valid token sends Bearer with CSRF', async (t) => {
  const { api, view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(new URL(url).origin, origin);
    return options.headers.Authorization === 'Bearer ' + valid ? status() : denied();
  });
  await view.checkAccess();
  assert.equal(view.tokenForm.hidden, false);
  assert.equal(view.commandForm.hidden, true);
  assert.equal(view.input, view.tokenInput);
  assert.equal(view.tokenInput.attributes.type, 'password');
  view.tokenInput.value = 'draft';
  await view.checkAccess();
  assert.equal(view.tokenInput.value, 'draft');
  view.tokenInput.events.keydown({ key: 'Escape', preventDefault() {} });
  assert.equal(view.tokenInput.value, '');
  assert.equal(view.tokenForm.hidden, true);
  assert.equal(view.input, view.commandInput);
  await assert.rejects(api.get('/status'), { status: 401 });
  view.tokenInput.value = valid;
  let submitPrevented = false;
  await view.tokenForm.events.submit({ preventDefault() { submitPrevented = true; } });
  assert.equal(submitPrevented, true);
  assert.equal(view.tokenInput.value, '');
  assert.equal(view.tokenForm.hidden, true);
  assert.equal(view.input, view.commandInput);
  assert.ok(!JSON.stringify(view.tokenForm).includes(valid));
  assert.ok(!JSON.stringify(api).includes(valid));
  await api.post('/query', { input: 'question' });
  const [url, options] = fetch.mock.calls.at(-1).arguments;
  assert.equal(url, origin + '/api/query');
  assert.equal(options.headers.Authorization, 'Bearer ' + valid);
  assert.equal(options.headers['X-CSRF-Token'], 'test-csrf');
  assert.equal(options.redirect, 'error');
  api.base = 'https://other.invalid/api';
  await assert.rejects(api.get('/status'));
  api.base = '';
  await assert.rejects(api.get('/status'));
  assert.equal(fetch.mock.callCount(), 5);
});

test('invalid format is rejected locally and an incorrect token is never reused', async (t) => {
  const { api, view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async () => denied());
  view.showTokenPrompt();
  for (const invalid of ['a'.repeat(31), 'a'.repeat(257), 'ä'.repeat(32), 'a'.repeat(32) + '\n']) {
    view.tokenInput.value = invalid;
    await view.submitToken();
    assert.match(view.tokenMessage.textContent, /32 to 256/);
    assert.equal(view.tokenInput.value, '');
  }
  assert.equal(fetch.mock.callCount(), 0);
  view.tokenInput.value = 'a'.repeat(32);
  await view.submitToken();
  assert.equal(view.tokenMessage.textContent, 'Invalid API token.');
  assert.equal(view.tokenForm.hidden, false);
  await assert.rejects(api.checkAccess(), { status: 401 });
  assert.equal(fetch.mock.calls[1].arguments[1].headers.Authorization, undefined);
});

test('a later 401 drops the token and never replays a rejected write', async (t) => {
  const { api, view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async () => status());
  await api.verifyToken('a'.repeat(256));
  fetch.mock.mockImplementation(async () => denied());
  await assert.rejects(api.post('/query', { input: 'question' }), { status: 401 });
  assert.equal(fetch.mock.callCount(), 2);
  assert.equal(view.tokenForm.hidden, false);
  await assert.rejects(api.checkAccess(), { status: 401 });
  assert.equal(fetch.mock.calls[2].arguments[1].headers.Authorization, undefined);
});

test('403, a network failure and a timeout are reported without a token prompt', async (t) => {
  const { view } = terminal();
  const messages = [];
  view.screen.write = (message) => messages.push(message);
  const fetch = t.mock.method(globalThis, 'fetch', async () => new Response('Denied', { status: 403 }));
  await view.checkAccess();
  fetch.mock.mockImplementation(async () => { throw new Error('offline'); });
  await view.checkAccess();
  const originalTimeout = Api.timeout;
  Api.timeout = 5;
  t.after(() => { Api.timeout = originalTimeout; });
  fetch.mock.mockImplementation((_, { signal }) => new Promise((resolve, reject) => {
    signal.addEventListener('abort', () => reject(new Error('aborted')), { once: true });
  }));
  await view.checkAccess();
  assert.deepEqual(messages, [
    'ERROR: Access denied.',
    'ERROR: Server unreachable. Check the connection.',
    'ERROR: Server not responding. Please try again.',
  ]);
  assert.equal(view.tokenForm.hidden, true);
  assert.equal(fetch.mock.callCount(), 3);
});
