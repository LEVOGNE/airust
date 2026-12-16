const assert = require('node:assert/strict');
const { test } = require('node:test');
const { Api, Screen, Shell, TerminalView, Theme } = require('../src/web/static/app.js');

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
  get lastChild() { return this.children.at(-1); }
  get childElementCount() { return this.children.length; }
  scrollIntoView() {}
  focus() {}
}

globalThis.document = {
  createElement: () => new Element(),
  createTextNode: (text) => text,
  cookie: 'csrf=test-csrf',
  querySelectorAll: () => [],
  documentElement: { dataset: {} },
};
const forbidden = () => assert.fail('authentication must not use storage, history, the shell or the log');
for (const name of ['localStorage', 'sessionStorage', 'history']) {
  Object.defineProperty(globalThis, name, { get: forbidden, configurable: true });
}

function terminal() {
  const api = new Api();
  const theme = new Theme({ get: () => 'dark', set: forbidden });
  const view = new TerminalView({ api, theme });
  view.commandForm = { hidden: false };
  view.commandInput = { focus() {} };
  view.shell = { execute: forbidden };
  view.screen = { write: forbidden };
  view.buildTokenPrompt();
  api.onUnauthorized = () => view.showTokenPrompt();
  return { api, theme, view };
}

test('open terminal probes status once and loads the saved theme without writing', async (t) => {
  const { theme, view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(options.method, 'GET');
    assert.equal(options.body, undefined);
    assert.equal(options.headers.Authorization, undefined);
    return url.endsWith('/settings') ? Response.json({ theme: 'light' }) : status();
  });
  await view.checkAccess();
  assert.deepEqual(fetch.mock.calls.map(({ arguments: [url] }) => url), [origin + '/api/status', origin + '/api/settings']);
  assert.equal(theme.mode, 'light');
  assert.equal(document.documentElement.dataset.theme, 'light');
  assert.equal(view.tokenForm.hidden, true);
  assert.equal(view.commandForm.hidden, false);
});

test('plaintext 401 opens one masked input, cancellation clears it and a valid token sends Bearer with CSRF', async (t) => {
  const { api, theme, view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(new URL(url).origin, origin);
    if (options.headers.Authorization !== 'Bearer ' + valid) return denied();
    return url.endsWith('/settings') ? Response.json({ theme: 'light' }) : status();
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
  assert.equal(theme.mode, 'light');
  assert.equal(fetch.mock.calls[4].arguments[0], origin + '/api/settings');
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
  assert.equal(fetch.mock.callCount(), 6);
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

test('status 200 followed by settings 401 drops the token and opens one prompt', async (t) => {
  const { api, view } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async () => status());
  await api.verifyToken(valid);
  fetch.mock.mockImplementation(async (url) => (url.endsWith('/settings') ? denied() : status()));
  await view.checkAccess();
  assert.deepEqual(fetch.mock.calls.slice(1).map(({ arguments: [url] }) => url), [origin + '/api/status', origin + '/api/settings']);
  assert.equal(view.tokenForm.hidden, false);
  assert.equal(view.commandForm.hidden, true);
  fetch.mock.mockImplementation(async () => denied());
  await view.checkAccess();
  assert.equal(fetch.mock.calls.at(-1).arguments[1].headers.Authorization, undefined);
  assert.equal(fetch.mock.callCount(), 4);
});

test('an error text that echoes the token shows a placeholder instead', async (t) => {
  const { api } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async () => status());
  await api.verifyToken(valid);
  fetch.mock.mockImplementation(async () => new Response(`upstream refused Bearer ${valid}, ${valid}`, { status: 502, headers: { 'content-type': 'text/plain' } }));
  await assert.rejects(api.get('/status'), { status: 502, message: 'upstream refused Bearer [token], [token]' });
  const error = { code: 'proxy', message: `header ${valid}` };
  fetch.mock.mockImplementation(async () => Response.json({ error }, { status: 400 }));
  await assert.rejects(api.get('/status'), { status: 400, code: 'proxy', message: 'header [token]' });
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
    'ERROR: Denied',
    'ERROR: Server unreachable. Check the connection.',
    'ERROR: Server not responding. Please try again.',
  ]);
  assert.equal(view.tokenForm.hidden, true);
  assert.equal(fetch.mock.callCount(), 3);
});

test('new chat title keeps an emoji at code point 59 or 60 whole', async (t) => {
  const { api, theme } = terminal();
  const fetch = t.mock.method(globalThis, 'fetch', async (url) => url.endsWith('/chats')
    ? Response.json({ id: 1 })
    : Response.json({ response: 'answer', confidence: 1, agent: 'test' }));
  for (const prefixLength of [58, 59]) {
    const shell = new Shell({ api, theme }, { write() {} });
    const question = 'x'.repeat(prefixLength) + '😀suffix';
    await shell.ask(question);
    const [, chat] = fetch.mock.calls.at(-2).arguments;
    const [, query] = fetch.mock.calls.at(-1).arguments;
    assert.equal(JSON.parse(chat.body).title, 'x'.repeat(prefixLength) + '😀' + 's'.repeat(59 - prefixLength));
    assert.deepEqual(JSON.parse(query.body), { input: question, chat_id: 1 });
  }
});

test('4096 UTF-8 bytes are accepted and 2049 umlauts make no API request', async (t) => {
  const { api, theme } = terminal();
  const lines = [];
  const shell = new Shell({ api, theme }, { write(...line) { lines.push(line); } });
  const fetch = t.mock.method(globalThis, 'fetch', async (url) => url.endsWith('/chats')
    ? Response.json({ id: 1 })
    : Response.json({ response: 'answer', confidence: 1, agent: 'test' }));
  await shell.ask('ä'.repeat(2049));
  assert.equal(fetch.mock.callCount(), 0);
  assert.equal(shell.chatId, null);
  assert.deepEqual(lines, [['ERROR: Query must contain 1 to 4096 bytes.', 'error']]);
  await shell.ask('ä'.repeat(2048));
  assert.equal(fetch.mock.callCount(), 2);
  assert.equal(shell.chatId, 1);
});

test('plaintext 400 and 403 display literal text limited to 512 characters', async (t) => {
  const { api, theme } = terminal();
  const screen = new Screen();
  const shell = new Shell({ api, theme }, screen);
  const fetch = t.mock.method(globalThis, 'fetch', async () => new Response('<b>Query rejected</b>', { status: 400 }));
  await shell.execute('STATUS');
  assert.equal(screen.log.children.at(-2).textContent, 'ERROR: <b>Query rejected</b>');
  const full = 'x' + '😀'.repeat(511);
  fetch.mock.mockImplementation(async () => new Response(full + '😀tail', { status: 403 }));
  await shell.execute('STATUS');
  assert.equal(screen.log.children.at(-2).textContent, 'ERROR: ' + full);
});

test('JSON errors keep their message, code and fields', async (t) => {
  const { api } = terminal();
  const error = { code: 'input', message: 'Invalid input', fields: { input: 'required' } };
  const fetch = t.mock.method(globalThis, 'fetch', async () => Response.json({ error }, { status: 400 }));
  await assert.rejects(api.get('/status'), { status: 400, ...error });
  fetch.mock.mockImplementation(async () => Response.json('unstructured', { status: 400 }));
  await assert.rejects(api.get('/status'), { status: 400, message: Api.fallback });
});

test('query applies the returned theme and the older startup response cannot override it', { timeout: 1000 }, async (t) => {
  const { api, theme, view } = terminal();
  const shell = new Shell({ api, theme }, new Screen());
  let releaseSettings;
  const pendingSettings = new Promise((resolve) => { releaseSettings = resolve; });
  let loadingSettings;
  const settingsStarted = new Promise((resolve) => { loadingSettings = resolve; });
  t.mock.method(globalThis, 'fetch', async (url) => {
    if (url.endsWith('/settings')) {
      loadingSettings();
      return pendingSettings;
    }
    if (url.endsWith('/chats')) return Response.json({ id: 1 });
    if (url.endsWith('/query')) return Response.json({
      response: 'Settings updated',
      confidence: 1,
      agent: 'test',
      settings_changed: [{ key: 'theme', value: 'light' }],
    });
    return status();
  });
  const startup = view.checkAccess();
  await settingsStarted;
  await shell.execute('/settings light');
  releaseSettings(Response.json({ theme: 'dark' }));
  await startup;
  assert.equal(theme.mode, 'light');
  assert.equal(document.documentElement.dataset.theme, 'light');
});

test('a failed settings save displays the server error and keeps the theme', async (t) => {
  const { api, theme } = terminal();
  const screen = new Screen();
  const shell = new Shell({ api, theme }, screen);
  shell.chatId = 1;
  const revision = theme.settingsRevision;
  const fetch = t.mock.method(globalThis, 'fetch', async () => new Response(
    'Set setting error: forced setting write', { status: 500 },
  ));

  await shell.execute('/settings light red background');

  assert.equal(fetch.mock.callCount(), 1);
  const [url, options] = fetch.mock.calls[0].arguments;
  assert.equal(url, origin + '/api/query');
  assert.equal(options.method, 'POST');
  assert.deepEqual(JSON.parse(options.body), { input: '/settings light red background', chat_id: 1 });
  assert.equal(screen.log.children.at(-2).textContent, 'ERROR: Set setting error: forced setting write');
  assert.equal(theme.mode, 'dark');
  assert.equal(theme.settingsRevision, revision);
  assert.equal(document.documentElement.dataset.theme, 'dark');
});
