#!/usr/bin/env node
/*
  bld web: the BOLD compiler for JavaScript hosts.

  This used to be a separate compiler for apps. It is now the same Rust
  compiler that powers bld, built to WebAssembly, so the terminal, Node and the
  Playground can never disagree about what BOLD means.

  Usage:
    node bld-web.js build <file.bold> [outDir]
    node bld-web.js check <file.bold>

  Or from code:
    const { compile } = require("./bld-web.js");
    compile(source)   // { ok, kind, html | output, pages, errors }
*/

"use strict";

/* Runs in browsers too, so everything it needs is passed in. */
function load(wasmBytes) {
  const api = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;
  function pass(to, input) {
    const text = new TextEncoder().encode(input);
    const at = api.bold_alloc(text.length);
    new Uint8Array(api.memory.buffer, at, text.length).set(text);
    const packed = BigInt.asUintN(64, api[to](at, text.length));
    const ptr = Number(packed & 0xffffffffn), len = Number(packed >> 32n);
    const json = new TextDecoder().decode(new Uint8Array(api.memory.buffer, ptr, len));
    api.bold_free(ptr, len);
    return JSON.parse(json);
  }
  const compile = source => pass("bold_compile", source);
  // Several files, formatting and the stand-in for BOLD Base: see bld/src/wasm.rs.
  compile.call = request => pass("bold_call", JSON.stringify(request));
  return compile;
}

if (typeof module !== "undefined" && typeof require === "function") {
  const fs = require("fs");
  const path = require("path");
  const compile = load(fs.readFileSync(path.join(__dirname, "bld.wasm")));
  module.exports = { compile, load };

  if (require.main === module) {
    const [, , cmd, file, outDir] = process.argv;
    if (!file || !["build", "check"].includes(cmd)) {
      console.log("Usage: node bld-web.js build <file.bold> [outDir]");
      console.log("       node bld-web.js check <file.bold>");
      process.exit(1);
    }
    const r = compile(fs.readFileSync(file, "utf8"));
    if (!r.ok) {
      for (const e of r.errors) console.error(`  error [${file}:${e.line}] ${e.message}`);
      process.exit(1);
    }
    if (r.kind !== "app") {
      console.error("  error this file is a program, not an app. Use: bld run " + file);
      process.exit(1);
    }
    if (cmd === "check") {
      console.log("  ok    " + r.name + " compiles clean. Pages: " + r.pages.join(", "));
    } else {
      const dir = outDir || path.join(path.dirname(file), "dist");
      fs.mkdirSync(dir, { recursive: true });
      fs.writeFileSync(path.join(dir, "index.html"), r.html);
      console.log("  ok    built \"" + r.name + "\" (" + r.pages.length + " pages)");
      console.log("  out   " + path.join(dir, "index.html"));
    }
  }
}
