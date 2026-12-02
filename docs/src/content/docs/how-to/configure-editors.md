---
title: Configure editors
description: Configure Pactole syntax highlighting, diagnostics and formatting in your editor.
sidebar:
  order: 3
---

Pactole provides two editor integrations:

- a Tree-sitter grammar for syntax highlighting and structural editor features;
- `pactole-lsp` for diagnostics, completions and date-related code actions.

The `pactole` command-line tool provides formatting through `pactole fmt -`.
The formatter reads the complete document from standard input and writes the
formatted document to standard output, which makes it suitable for editor
integrations.

## Zed

### Install the Pactole extension

Install the Pactole extension from the Zed extensions panel. The extension
provides the Pactole grammar, highlighting queries and language-server
registration.

For local development from a Pactole checkout, use Zed's command palette:

```text
zed: install dev extension
```

Select the `editors/zed` directory. After changing the grammar or extension,
run:

```text
zed: reload window
```

### Configure diagnostics

The extension registers `pactole-lsp`. To analyze the complete journal and its
included files, configure the root journal through Zed's language-server
initialization options in `settings.json`:

```json
{
  "lsp": {
    "pactole-lsp": {
      "initialization_options": {
        "journal_file": "main.pactole"
      }
    }
  }
}
```

The path is resolved relative to the workspace root. Without `journal_file`,
the language server analyzes only the currently open document.

### Configure formatting

Zed does not configure external formatters in the language extension's
`config.toml`. Configure the formatter in `settings.json` instead:

```json
{
  "languages": {
    "Pactole": {
      "formatter": {
        "external": {
          "command": "pactole",
          "arguments": ["fmt", "-"]
        }
      },
      "format_on_save": "on"
    }
  }
}
```

Use `zed: open settings file` to open the user settings file. If the project
should carry this configuration for all contributors, put the same language
section in `.zed/settings.json` at the root of the project.

The `pactole` executable must be available in Zed's `PATH`:

```sh
which pactole
```

Install it with Cargo if necessary:

```sh
cargo install pactole-cli
```

### Validate `pactole.toml`

Install [Taplo](https://taplo.tamasfe.dev/) and the TOML extension for Zed.
The repository's `.taplo.toml` associates `pactole.toml` with the Pactole
schema in `schemas/pactole.schema.json`. Taplo then provides TOML completion
and diagnostics for Pactole-specific sections and keys in Zed.

The Pactole Zed extension registers Taplo for TOML files. If Taplo is not on
your `PATH`, configure its location in `settings.json`:

```json
{
  "lsp": {
    "taplo": {
      "binary": {
        "path": "/absolute/path/to/taplo"
      }
    }
  }
}
```

If you use a project checkout, no extra Zed-specific schema setting is needed:
open the project root so Taplo can discover `.taplo.toml`. The schema can also
be selected explicitly by putting this directive at the top of `pactole.toml`:

```toml
#:schema ./schemas/pactole.schema.json
```

The extension also attaches `pactole-lsp` to TOML files. In the tracked
`pactole.toml` it suggests the payees, accounts, commodities and account roots
of your journal (for example in `[[import.rules]]` `payee`, `counter_account`
or `[reports] uncategorized`), next to Taplo's schema completion. It requires
`journal_file` to be set in `initialization_options`. It never formats or
analyzes `pactole.toml` as a journal, and ignores other TOML files. After
updating the extension, reinstall it with `zed: install dev extension`.

You can format the current document manually with `editor: format`. If Zed
cannot start the formatter, inspect the error with `zed: open log`.

## Helix

The repository contains a complete Helix integration guide with instructions
for installing the grammar, linking the query files and configuring the
language server:

- [Helix integration guide](https://github.com/etienne-monier/pactole/blob/main/HELIX.md)

The essential language configuration is:

```toml
[[language]]
name = "pactole"
scope = "source.pactole"
file-types = ["pactole"]
language-servers = ["pactole-lsp"]
formatter = { command = "pactole", args = ["fmt", "-"] }
auto-format = true
```

The exact `language-server` block depends on the Helix version. The formatter
command is the same: it receives the full buffer on stdin and returns the
formatted buffer on stdout.

After installing or changing the grammar and queries, verify the integration
with:

```sh
hx --health pactole
```

## Other LSP editors

For an editor that supports the Language Server Protocol, configure:

```text
command: pactole-lsp
transport: stdio
```

If the editor supports LSP initialization options, pass the root journal:

```json
{
  "journal_file": "main.pactole"
}
```

Configure formatting as an external command with:

```text
command: pactole
arguments: fmt -
input: document on stdin
output: formatted document on stdout
```

The exact configuration syntax depends on the editor. The formatter does not
read or write the file directly; the editor is responsible for supplying the
buffer on stdin and applying stdout as the new document contents.

The TOML schema setup is editor-independent: configure a TOML language server
such as Taplo and point it at the shared `.taplo.toml` file.

## Current limitations

- `pactole-lsp` does not currently provide LSP formatting; use the external
  `pactole fmt -` command.
- The language server uses full-document synchronization rather than
  incremental synchronization.

See [Use the Pactole language server](/how-to/use-the-lsp/) for the LSP
features and [Format a ledger](/how-to/format-a-ledger/) for the formatter's
canonical layout and configuration options.
