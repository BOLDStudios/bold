// Runs inside VS Code, with the packaged extension installed the way a person
// would install it. Started by run.mjs.
const vscode = require("vscode");
const assert = require("node:assert/strict");
const { writeFileSync } = require("node:fs");
const { join } = require("node:path");

const until = async (what, look) => {
  const end = Date.now() + 20000;
  for (;;) {
    const found = await look();
    if (found) return found;
    if (Date.now() > end) throw new Error("never happened: " + what);
    await new Promise(r => setTimeout(r, 100));
  }
};

exports.run = async function () {
  const dir = process.env.BOLD_TEST_DIR, lines = [];
  const ok = name => lines.push("ok   " + name);
  try {
    lines.push("VS Code " + vscode.version);
    const app = vscode.Uri.file(join(dir, "app.bold")), part = vscode.Uri.file(join(dir, "cards.bold"));
    const document = await vscode.workspace.openTextDocument(app);
    const editor = await vscode.window.showTextDocument(document);
    assert.equal(document.languageId, "bold");
    const extension = vscode.extensions.getExtension("boldstudios.bold-language");
    assert.ok(extension, "the extension is installed");
    assert.ok(!extension.extensionPath.includes("live-test") && extension.extensionPath.includes("extensions"), extension.extensionPath);
    await until("the extension starts by itself", () => extension.isActive);
    ok("opening a .bold file starts the extension");

    const tokens = await vscode.commands.executeCommand("_workbench.captureSyntaxTokens", app);
    const scope = word => (tokens.find(t => t.c === word) || { t: "" }).t;
    for (const [word, want] of [["page", "keyword"], ["heading", "entity.name.tag"], ["Home", "entity.name.section"], ["filter", "entity.name.function"]]) {
      assert.ok(scope(word).includes(want), `${word} is ${scope(word)}`);
    }
    ok("highlighting comes from the BOLD grammar");

    const problems = uri => vscode.languages.getDiagnostics(uri);
    await new Promise(r => setTimeout(r, 1500));
    assert.deepEqual(problems(app).map(p => p.message), []);
    const change = async (doc, from, to) => {
      const at = doc.getText().indexOf(from);
      assert.ok(at >= 0, from);
      const edit = new vscode.WorkspaceEdit();
      edit.replace(doc.uri, new vscode.Range(doc.positionAt(at), doc.positionAt(at + from.length)), to);
      await vscode.workspace.applyEdit(edit);
    };
    await change(document, "goto Person(p.id)", "goto Persn(p.id)");
    const found = await until("a problem while typing", () => problems(app)[0]);
    assert.equal(found.message, "there is no page named Persn. Did you mean Person?");
    assert.equal(document.lineAt(found.range.start.line).text.trim().startsWith("button \"Open\""), true);
    await change(document, "goto Persn(p.id)", "goto Person(p.id)");
    await until("the problem goes away", () => problems(app).length === 0);
    ok("a mistake is underlined while typing, and cleared when it is fixed");

    const cards = await vscode.workspace.openTextDocument(part);
    await vscode.window.showTextDocument(cards, vscode.ViewColumn.One, true);
    await new Promise(r => setTimeout(r, 800));
    assert.deepEqual(problems(part).map(p => p.message), []);
    await change(cards, 'icon "user"', 'icon "usr"');
    const inPart = await until("a problem in an imported file", () => problems(part)[0]);
    assert.equal(inPart.message, "there is no icon named usr. Did you mean user?");
    await change(cards, 'icon "usr"', 'icon "user"');
    await until("it goes away again", () => problems(part).length === 0);
    ok("an imported file is checked as part of its app");

    const words = async (uri, line, column) => (await vscode.commands.executeCommand("vscode.executeCompletionItemProvider", uri, new vscode.Position(line, column))).items.map(i => (typeof i.label === "string" ? i.label : i.label.label));
    const after = text => { const at = document.positionAt(document.getText().indexOf(text) + text.length); return words(app, at.line, at.character); };
    assert.ok((await after("people.")).includes("sortBy"));
    assert.ok((await after("goto ")).includes("Person"));
    assert.ok((await after('icon "')).includes("heart"));
    ok("completion knows methods, pages and icons");
    const at = document.positionAt(document.getText().indexOf("heading") + 2);
    const help = await vscode.commands.executeCommand("vscode.executeHoverProvider", app, at);
    assert.ok(help[0].contents[0].value.includes("Names a part of the page"));
    ok("pointing at a word explains it");

    await change(document, "  heading \"People\"", "      heading \"People\"");
    const edits = await vscode.commands.executeCommand("vscode.executeFormatDocumentProvider", app, { tabSize: 2, insertSpaces: true });
    assert.equal(edits.length > 0, true);
    await vscode.window.showTextDocument(document, vscode.ViewColumn.One);
    await vscode.commands.executeCommand("editor.action.formatDocument");
    assert.ok(document.getText().includes("\n  heading \"People\""));
    ok("Format Document tidies the file");

    await vscode.commands.executeCommand("bold.preview");
    const tab = await until("the preview opens", () => vscode.window.tabGroups.all.flatMap(g => g.tabs).find(t => /browser|localhost|people/i.test(t.label)));
    const place = t => vscode.window.tabGroups.all.find(g => g.tabs.some(x => x.label === t))?.viewColumn;
    await until("the preview is beside the code", () => vscode.window.activeTextEditor && place(tab.label) > vscode.window.activeTextEditor.viewColumn);
    ok(`the preview opens beside the code (${tab.label})`);
    writeFileSync(process.env.BOLD_TEST_OUT, lines.join("\n") + "\nPASSED\n");
    // Stay open a moment when a picture is wanted.
    await new Promise(r => setTimeout(r, Number(process.env.BOLD_TEST_HOLD || 0)));
  } catch (error) {
    writeFileSync(process.env.BOLD_TEST_OUT, lines.join("\n") + "\nFAILED " + (error.stack || error) + "\n");
    throw error;
  }
};
