// The BOLD extension for VS Code. Highlighting comes from the grammar in
// syntaxes/. Problems, completion, help and formatting come from `bld lsp`, and
// the preview from `bld dev`: the same compiler that builds your apps, so the
// editor and the build can never disagree.
const vscode = require("vscode");
const { LanguageClient, TransportKind } = require("vscode-languageclient/node");
const { spawn } = require("node:child_process");
const { createServer } = require("node:net");
const { readFileSync } = require("node:fs");

let client;
/** Running previews: the file of an app, and its bld dev. */
const previews = new Map();
const bld = () => vscode.workspace.getConfiguration("bold").get("bldPath") || "bld";

exports.activate = async function (context) {
  context.subscriptions.push(vscode.commands.registerCommand("bold.preview", preview));
  const command = bld();
  client = new LanguageClient(
    "bold",
    "BOLD",
    { command, args: ["lsp"], transport: TransportKind.stdio },
    { documentSelector: [{ language: "bold" }] }
  );
  try {
    await client.start();
  } catch (error) {
    client = undefined;
    vscode.window.showWarningMessage(
      `BOLD could not start "${command}". Highlighting still works. For problems as you type, install bld or set bold.bldPath in Settings.`
    );
  }
};

exports.deactivate = function () {
  for (const { run } of previews.values()) run.kill();
  previews.clear();
  return client ? client.stop() : undefined;
};

function freePort() {
  return new Promise((done, fail) => {
    const probe = createServer().once("error", fail);
    probe.listen(0, "127.0.0.1", () => {
      const { port } = probe.address();
      probe.close(() => done(port));
    });
  });
}

/** Serve the app in the current file and show it beside the code. It reloads on every save. */
async function preview() {
  const document = vscode.window.activeTextEditor?.document;
  if (!document || document.languageId !== "bold") return;
  const column = vscode.window.activeTextEditor.viewColumn;
  await document.save();
  const file = document.uri.fsPath;
  if (!/^app[ "]/m.test(readFileSync(file, "utf8"))) {
    vscode.window.showInformationMessage("Open the file that starts with app to preview it.");
    return;
  }
  let shown = previews.get(file);
  if (!shown) {
    const port = await freePort();
    const run = spawn(bld(), ["dev", file, String(port)], { stdio: ["ignore", "pipe", "pipe"] });
    shown = { run, url: `http://localhost:${port}/` };
    previews.set(file, shown);
    run.on("exit", () => previews.delete(file));
    const started = await new Promise(done => {
      run.stdout.once("data", () => done(true));
      run.once("error", () => done(false));
      run.once("exit", () => done(false));
    });
    if (!started) {
      previews.delete(file);
      vscode.window.showErrorMessage(`BOLD could not start "${bld()} dev". Install bld or set bold.bldPath in Settings.`);
      return;
    }
  }
  const url = await vscode.env.asExternalUri(vscode.Uri.parse(shown.url));
  try {
    await vscode.commands.executeCommand("simpleBrowser.api.open", url, { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true });
    await beside(document, column);
  } catch {
    await vscode.env.openExternal(url);
  }
}

// Newer versions of VS Code open the page in front of the code, whatever column
// was asked for. Move it to the right, and go back to the code.
async function beside(document, column) {
  const code = vscode.window.tabGroups.all.find(g => g.viewColumn === column);
  const front = code && code.activeTab;
  if (!front || (front.input instanceof vscode.TabInputText && front.input.uri.toString() === document.uri.toString())) return;
  await vscode.commands.executeCommand("workbench.action.moveEditorToRightGroup");
  await vscode.window.showTextDocument(document, { viewColumn: column });
}
