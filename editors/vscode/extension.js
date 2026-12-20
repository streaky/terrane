'use strict';

const fs = require('node:fs/promises');
const path = require('path');
const vscode = require('vscode');

function startDecorations(context) {
  let disposed = false;
  let decorationDisposable;
  let outputChannel;
  function reportFailure(error) {
    const message = error instanceof Error ? error.stack || error.message : String(error);
    try {
      if (disposed) {
        console.error(`Rust block decorations unavailable: ${message}`);
        return;
      }
      if (!outputChannel) {
        outputChannel = vscode.window.createOutputChannel('Terrane');
        context.subscriptions.push(outputChannel);
      }
      outputChannel.appendLine(`Rust block decorations unavailable: ${message}`);
    } catch (reportingError) {
      console.error(`Rust block decorations unavailable: ${message}`, reportingError);
    }
  }
  const lifecycle = new vscode.Disposable(() => {
    disposed = true;
    decorationDisposable?.dispose();
  });
  context.subscriptions.push(lifecycle);
  try {
    const { createRustBlockDecorations } = require('./rust-block-decorations');
    Promise.resolve(createRustBlockDecorations())
      .then(disposable => {
        if (disposed) disposable.dispose();
        else decorationDisposable = disposable;
      })
      .catch(reportFailure);
  } catch (error) {
    reportFailure(error);
  }
}

let client;

async function isExecutable(file) {
  try {
    await fs.access(file, fs.constants.X_OK);
    return (await fs.stat(file)).isFile();
  } catch (error) {
    if (['ENOENT', 'ENOTDIR', 'EACCES', 'ELOOP'].includes(error.code)) return false;
    throw error;
  }
}

async function serverPath(searchPath = process.env.PATH ?? '') {
  const folders = vscode.workspace.workspaceFolders;
  const folder = folders?.length === 1 ? folders[0] : undefined;
  const configured = vscode.workspace
    .getConfiguration('terrane', folder?.uri)
    .get('server.path', '')
    .trim();
  if (configured) {
    if (!path.isAbsolute(configured) && (!folder || !vscode.workspace.isTrusted)) {
      throw new Error('Use an absolute terrane.server.path outside a trusted single-folder workspace.');
    }
    const file = path.isAbsolute(configured) ? path.normalize(configured) : path.resolve(folder.uri.fsPath, configured);
    if (await isExecutable(file)) return file;
    throw new Error(`Terrane language server is missing or not executable at ${file}. Check terrane.server.path.`);
  }

  // The language client starts in the workspace. Never search it implicitly.
  for (const directory of searchPath.split(path.delimiter)) {
    if (!path.isAbsolute(directory)) continue;
    const file = path.join(directory, 'terrane-language-server');
    if (await isExecutable(file)) return file;
  }
  throw new Error('Cannot find terrane-language-server on the VS Code extension host’s PATH. Install it on that host or set terrane.server.path, then reload the window.');
}

async function activate(context) {
  const build = require('./debugger').registerDebugger(vscode, context);
  const start = () => startTerraneServices(context, build).catch(error => {
    const message = error instanceof Error ? error.message : String(error);
    void vscode.window.showErrorMessage(`Terrane initialization failed: ${message}`);
  });
  context.subscriptions.push(require('./security-wrap').registerSecurityWrap(vscode));
  require('./security-region-decorations').registerSecurityRegions(vscode, context);
  if (vscode.workspace.textDocuments.some(doc => doc.languageId === 'terrane')) {
    await start();
  } else {
    const listener = vscode.workspace.onDidOpenTextDocument(doc => {
      if (doc.languageId !== 'terrane') return;
      listener.dispose();
      return start();
    });
    context.subscriptions.push(listener);
  }
}

async function startTerraneServices(context, build) {
  require('./build-view').registerBuildView(vscode, context, build);
  startDecorations(context);
  const command = await serverPath();
  const { LanguageClient } = require('vscode-languageclient/node');
  client = new LanguageClient(
    'terraneLanguageServer',
    'Terrane Language Server',
    { command },
    {
      initializationOptions: () => ({
        allowConsumerExecution: vscode.workspace.isTrusted,
      }),
      documentSelector: [
        { scheme: 'file', language: 'terrane' },
        { scheme: 'untitled', language: 'terrane' },
      ],
      synchronize: {
        configurationSection: 'terrane',
      },
    },
  );
  try {
    await client.start();
  } catch {
    // The language client already reports connection failures and handles retries.
    // Keep the reference in case an automatic restart succeeds after this rejection.
    return;
  }
  context.subscriptions.push(client);
  context.subscriptions.push(vscode.workspace.onDidGrantWorkspaceTrust(async () => {
    await client.restart();
  }));
}

async function deactivate() {
  if (client?.isRunning()) await client.stop();
  client = undefined;
}

module.exports = { activate, deactivate, serverPath };
