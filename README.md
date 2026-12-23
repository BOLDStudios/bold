# BOLD

BOLD is the in-house technology ecosystem of BOLD Ventures: our own programming language, our own Rust-built toolchain (bld), our own operating environment (BOLD OS), and our own developer terminal (BOLD Code). Built to advance the Kingdom of God through excellent work.

## What is in this repository

`bld/` is the BOLD compiler and CLI, built completely in Rust: lexer (`src/lexer/`), parser (`src/parser/`), type checker (`src/typechecker/`), code generation (`src/codegen/`, a bytecode virtual machine and a JavaScript backend) and the app layer (`src/app/`). `bld/examples/` holds real .bold programs. `bold-web/` holds example apps, the compiler built to WebAssembly (`bld.wasm`) and the generator for the BOLD Playground. `editors/vscode/` is the VS Code extension: highlighting, problems as you type, completion, formatting and a live preview. `bold-web/workspace/` holds the projects BOLD Code opens with. `bench/` races compiled BOLD against React, Svelte and hand-written JavaScript. `site/` is the public BOLD ecosystem website, including BOLD OS, the BOLD Code Terminal, and the Playground as self-contained apps. `docs/` holds the language specification, the Learn BOLD course, and the platform roadmap.

## Quick start

Build the compiler (requires Rust):

    cd bld
    cargo build --release
    ./target/release/bld run examples/hello.bold

Commands: `bld run <file>.bold` executes a program, `bld build <file>.bold` builds an app, `bld dev <file>.bold` serves an app and reloads it on every save, `bld check <file>.bold` reports problems, `bld fmt <file>.bold` formats source in place, `bld base` lists and sets up the shared data of an app, and `bld lsp` is the language server for editors.

Work on a live app:

    ./target/release/bld dev ../bold-web/examples/social/app.bold

`bld dev` also stands in for BOLD Base, so accounts and shared data work on your own computer before there is a real database, and gives the app a small data server under `/data/`. Both keep their data in a file beside the app.

`bold-web/examples/` holds seven apps: `social/` (the heart of BOLD Social in three files: accounts, a live feed with photos, prayer, replies, search, profiles, light and dark, and it installs on a phone), `studio.bold` (a dashboard with a sidebar, icons, tabs, a table and a dialog), `feed.bold` (components, saved state, a custom theme), `wall.bold` (a shared wall that reads from and sends to a server), `pipeline.bold` (forms, filters, totals), `live-data.bold` (typed loading from a server) and `his-glory.bold` (a static site).

## The language in ten lines

    import system

    struct Developer {
        name: String
        experienceYears: Int
    }

    fn main() {
        let dev = Developer { name: "Andras", experienceYears: 8 }
        system.print(dev.name)
    }

BOLD is strictly and statically typed with zero implicit conversions, immutable-by-default bindings (let vs mut), and compile-time proof that every function returns on every path. Read `docs/BOLD-SPEC.md` for the full specification and `docs/LEARN-BOLD.md` to learn the language in an afternoon.

## A live app in ten lines

    app "Counter"

    state count = 0
    derive double = count * 2

    page Home at "/"
      heading "{count} doubled is {double}"
      row
        button "Add one" do count = count + 1
        button "Reset" quiet disabled count == 0 do count = 0

The compiler works out exactly what each state affects and writes only those updates. There is no framework in the output.

## An app for a phone in ten lines

    app "My Album" "Songs and pictures from the road." icon "music" installable

    page Home at "/"
      heading "Tonight"
      audio "breath.mp3" "Take a Breath" "Brett Raio" poster "breath.jpg"
      video "opening.mp4" "Opening night" poster "opening.jpg" captions "opening.vtt"
      gallery 4
        image "one.jpg" "The hall, an hour before doors"
        image "two.jpg" "Sound check"
      if canInstall
        button "Get the app" icon "download" do installApp()

It has its own icon and window, and opens without a connection. `bld build` writes the page and the small files a device needs beside it. The compiler draws the icons.

## An app with accounts in ten lines

    app "Wall"
    base "dev"
    struct Note { id: String, text: String }
    collection notes of Note
    shared all from notes
    state draft = ""
    page Home at "/"
      SignIn()
      input "Say something" bind draft do add Note { text: draft } to notes
      each n in all.value by n.id
        text "{n.text}"

It runs on BOLD Base, from BOLD Studios. `base "dev"` uses a stand-in on your own computer until you put in the publishable key of a real database.

## Tests

    cd bld && cargo test                 # the language and the app checker
    node bold-web/test/parity.mjs        # bld, JavaScript and WebAssembly agree
    node bold-web/test/browser.mjs       # compiled apps in a real browser (needs playwright)
    node bold-web/test/stage.mjs         # films, songs, pictures, search, sheets, and apps that install (needs playwright)
    node bold-web/test/terminal.mjs      # BOLD Code, used the way a person would (needs playwright)
    node bold-web/test/playground.mjs    # the Playground and its lessons (needs playwright)
    node bold-web/test/base.mjs          # the BOLD Base stand-ins, and a real database if you name one
    node bold-web/test/dev.mjs           # the real dev server: reload on save, and the data server (needs playwright)
    node bold-web/test/lsp.mjs           # the language server, spoken to as an editor would
    node bold-web/test/docs.mjs          # every whole program in the docs compiles
    node bold-web/test/damage.mjs        # thousands of broken programs: the compiler must never crash
    cd editors/vscode && npm install && npm test   # the highlighting grammar

    node editors/vscode/live-test/run.mjs <path to VS Code>   # the extension inside a real VS Code

After changing the compiler, run `bold-web/build-wasm.sh` so the Playground and BOLD Code get the same version, then `node bold-web/make-terminal.js` to rebuild `site/terminal.html`.

## Deployment

The site deploys on Netlify: publish directory `site`, and the build command generates the Playground and BOLD Code and packages the toolkit zip into `site/downloads/` at deploy time.

Designed and Developed by BOLD Studios.
