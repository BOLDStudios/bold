// Installs the packaged extension in a real VS Code and tries it there.
//
//   node editors/vscode/live-test/run.mjs /path/to/code [picture.png]
//
// The first argument is VS Code's own program (…/VSCode-linux-x64/code). On a
// machine without a screen, run it under xvfb-run.
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url)), extension = dirname(here);
const code = resolve(process.argv[2]), picture = process.argv[3];
const bld = resolve(extension, "../../bld/target/release/bld");
const vsix = readdirSync(extension).filter(f => f.endsWith(".vsix")).sort().at(-1);
if (!vsix || !existsSync(bld)) throw new Error("build bld and package the extension first");
const dir = mkdtempSync(join(tmpdir(), "bold-vscode-")), user = join(dir, "user"), extensions = join(dir, "extensions"), out = join(dir, "out.txt");
const flags = ["--no-sandbox", "--disable-gpu", "--user-data-dir", user, "--extensions-dir", extensions];
execFileSync("mkdir", ["-p", join(user, "User"), join(dir, "work")]);
writeFileSync(join(user, "User/settings.json"), JSON.stringify({
  "bold.bldPath": bld, "workbench.startupEditor": "none", "chat.disableAIFeatures": true, "workbench.welcomePage.experimentalOnboarding": false, "security.workspace.trust.enabled": false, "telemetry.telemetryLevel": "off",
  "update.mode": "none", "window.commandCenter": false, "chat.commandCenter.enabled": false, "workbench.colorTheme": "Default Dark Modern", "editor.minimap.enabled": false,
}));
writeFileSync(join(dir, "work/app.bold"), `app "People"
  theme midnight and light

import "cards.bold"

struct Someone {
    id: Int
    name: String
    close: Bool
}

state people = [
    Someone { id: 1, name: "Maya Okafor", close: true },
    Someone { id: 2, name: "Jon Reyes", close: false }
]
derive friends = people.filter(p => p.close)

page Home at "/" icon "home"
  heading "People"
  text "{friends.length()} close friends"
  each p in people.sortBy(p => p.name) by p.id
    Face(p.name)
      button "Open" small icon "arrow-right" goto Person(p.id)

page Person(id: Int) at "/person/{id}"
  button "Back" quiet goto back
  each p in people.filter(p => p.id == id) by p.id
    heading "{p.name}"
`);
writeFileSync(join(dir, "work/cards.bold"), `component Face(name: String)
  card
    row spread
      row tight
        avatar "{name}"
        text "{name}" strong
        icon "user" small
      slot
`);
const cli = join(dirname(code), "bin/code");
const installed = spawnSync(cli, ["--install-extension", join(extension, vsix), "--force", ...flags], { encoding: "utf8" });
console.log(installed.stdout.trim().split("\n").at(-1));
const env = { ...process.env, BOLD_TEST_DIR: join(dir, "work"), BOLD_TEST_OUT: out, BOLD_TEST_HOLD: picture ? "9000" : "0" };
delete env.ELECTRON_RUN_AS_NODE;
const run = spawn(code, [...flags, "--extensionDevelopmentPath=" + here, "--extensionTestsPath=" + join(here, "suite.js"), join(dir, "work")], { env, stdio: "ignore" });
const ended = new Promise(done => run.on("exit", done));
const limit = setTimeout(() => run.kill(), 150000);
if (picture) {
  while (!existsSync(out) && run.exitCode === null) await new Promise(r => setTimeout(r, 200));
  await new Promise(r => setTimeout(r, 4000));
  spawnSync("import", ["-window", "root", picture]);
}
await ended;
clearTimeout(limit);
const result = existsSync(out) ? readFileSync(out, "utf8") : "FAILED VS Code ended before the test did\n";
process.stdout.write(result);
process.exit(result.includes("\nPASSED") ? 0 : 1);
