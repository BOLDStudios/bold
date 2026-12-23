# BOLD for VS Code

Support for .bold files: syntax highlighting, problems underlined as you type with the same messages `bld check` prints, completion and explanations for every word, format on demand, snippets for the common shapes, and a live preview beside your code.

Press the preview button at the top right of a .bold file, or run "BOLD: Preview App" from the command palette. It runs `bld dev`, so accounts and shared data work, and it reloads each time you save.

## Install

Open the Extensions view, choose "Install from VSIX..." in its menu, and pick the `bold-language` file. Highlighting works straight away.

Everything but highlighting comes from the compiler, so the `bld` program needs to be installed. If it is not on your PATH, set `bold.bldPath` in Settings to where it is.

## Build it yourself

    npm install
    npm test          # checks the grammar against real BOLD code
    npm run package   # writes bold-language-<version>.vsix

`live-test/run.mjs` opens a real VS Code, writes an app in it and checks each feature. Its first lines say how to run it.

## Other editors

Any editor that speaks the Language Server Protocol can run `bld lsp` for problems, completion, explanations and formatting. The grammar in `syntaxes/bold.tmLanguage.json` is a standard TextMate grammar.

Designed and Developed by BOLD Studios.
