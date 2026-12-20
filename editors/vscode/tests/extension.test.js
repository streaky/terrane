'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const Module = require('node:module');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');

function loadExtension(t, vscode, replacements = {}) {
  const entry = require.resolve('../extension');
  const load = Module._load;
  Module._load = function(request, parent, isMain) {
    if (parent?.filename === entry) {
      if (request === 'vscode') return vscode;
      if (Object.hasOwn(replacements, request)) return replacements[request];
    }
    return load.call(this, request, parent, isMain);
  };
  t.after(() => { Module._load = load; delete require.cache[entry]; });
  return require(entry);
}

test('server overrides are explicit and relative only in a trusted single folder', async t => {
  const folder = { uri: { fsPath: path.dirname(process.execPath) } };
  const workspace = { workspaceFolders: [folder], isTrusted: true };
  const scopes = [];
  let configured = `./${path.basename(process.execPath)}`;
  workspace.getConfiguration = (_, scope) => {
    scopes.push(scope);
    return { get: () => configured };
  };
  const { serverPath } = loadExtension(t, { workspace });
  assert.equal(await serverPath(), process.execPath);
  workspace.isTrusted = false;
  await assert.rejects(serverPath(), /absolute terrane\.server\.path/);
  workspace.isTrusted = true;
  workspace.workspaceFolders.push({ uri: { fsPath: '/another' } });
  await assert.rejects(serverPath(), /absolute terrane\.server\.path/);
  configured = process.execPath;
  assert.equal(await serverPath(), process.execPath);
  assert.deepEqual(scopes, [folder.uri, folder.uri, undefined, undefined]);
});

test('installed server lookup skips workspace-relative and unusable entries in PATH order', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'terrane server-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const [other, directory, blocked, installed] = ['other', 'dir', 'blocked', 'installed'].map(name => {
    const bin = path.join(root, name);
    fs.mkdirSync(bin);
    return bin;
  });
  const server = bin => path.join(bin, 'terrane-language-server');
  fs.symlinkSync(process.execPath, server(other));
  fs.mkdirSync(server(directory));
  fs.writeFileSync(server(blocked), '', { mode: 0o600 });
  fs.symlinkSync(process.execPath, server(installed));
  let configured = '';
  const workspace = { getConfiguration: () => ({ get: () => configured }) };
  const { serverPath } = loadExtension(t, { workspace });
  const unusable = ['', '.', path.relative(process.cwd(), other), directory, blocked];
  await assert.rejects(serverPath(unusable.join(path.delimiter)), /terrane-language-server.*PATH.*terrane\.server\.path/);
  const search = [...unusable, installed, other].join(path.delimiter);
  assert.equal(await serverPath(search), server(installed));
  configured = server(blocked);
  await assert.rejects(serverPath(search), /not executable.*blocked/);
});

test('Rust-only activation preserves markers and lazy explicit debugging', async t => {
  const started = [];
  let openDocument, watching = true;
  const disposable = { dispose() {} };
  const vscode = {
    workspace: {
      textDocuments: [{ languageId: 'rust' }],
      onDidOpenTextDocument(fn) { openDocument = fn; return { dispose() { watching = false; } }; },
      onDidGrantWorkspaceTrust: () => disposable,
      getConfiguration: () => ({ get: () => process.execPath }),
    },
    window: { createOutputChannel() { assert.fail('Unexpected output channel'); } },
    debug: {
      registerDebugConfigurationProvider(_, provider) { started.push('debug configuration'); assert.ok(provider); return disposable; },
      registerDebugAdapterDescriptorFactory(_, factory) { started.push('debug adapter'); assert.ok(factory); return disposable; },
    },
    Disposable: class { constructor(dispose) { this.dispose = dispose; } },
  };
  const { activate, deactivate } = loadExtension(t, vscode, {
    './security-wrap': { registerSecurityWrap() { started.push('wrap'); return disposable; } },
    './security-region-decorations': { registerSecurityRegions() { started.push('markers'); } },
    './build-view': { registerBuildView() { started.push('build view'); } },
    './rust-block-decorations': { createRustBlockDecorations() { started.push('Rust blocks'); return disposable; } },
    'vscode-languageclient/node': { LanguageClient: class {
      start() { started.push('language client'); }
      stop() {}
    } },
  });
  await activate({ subscriptions: [] });
  openDocument({ languageId: 'rust' });
  assert.deepEqual(started, ['debug configuration', 'debug adapter', 'wrap', 'markers']);
  assert.equal(watching, true);
  await openDocument({ languageId: 'terrane' });
  assert.deepEqual(started.slice(4), ['build view', 'Rust blocks', 'language client']);
  assert.equal(watching, false);
  await deactivate();
});
