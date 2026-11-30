---
title: Configuration
description: The pactole.toml schema, its layers, and the options of each section.
sidebar:
  order: 3
---

Every setting of Pactole lives in a single file, `pactole.toml`. The CLI and
the language server read the same schema, so a rule configured once applies
to both.

## Where the file lives

Pactole reads up to three layers, from the lowest precedence to the highest:

1. **The global layer** — `$XDG_CONFIG_HOME/pactole/pactole.toml` when
   `XDG_CONFIG_HOME` is set and non-empty, else `%APPDATA%\pactole\pactole.toml`
   on Windows, else `~/.config/pactole/pactole.toml`.
2. **The project layer** — a `pactole.toml` next to the journal being
   processed. For `pactole import-ofx`, it is the file given by `--into`
   instead.
3. **In-memory overrides** — the CLI's root flags and the language server's
   `initializationOptions`.

The global `--config <path>` flag replaces the discovery with that single
file: the global and the project layers are then not read at all.

:::caution
Pactole does **not** walk up the directory tree looking for a `pactole.toml`.
Only the two locations above are considered, so a configuration file cannot
silently come from an unexpected parent directory.
:::

## How the layers merge

The merge is per key, and it is intentionally boring:

- a scalar key defined by a higher layer replaces the lower one;
- a table merges entry by entry: `[import.accounts]` from the global layer
  and `[import.accounts]` from the project layer are **unioned**, the project
  winning on a duplicated account identifier;
- `[[import.rules]]` is replaced **as a whole block** by the highest layer
  that defines it — rules are never merged element-wise, because a rule is
  only meaningful as a whole.

Unknown keys are rejected per section, so a typo fails loudly instead of
being silently ignored:

```toml
[validation]
payee = "warn"
payye = "warn"   # error: unknown key `payye`
```

## `[validation]`

The severity of the business checks. Each key accepts three levels:

| Level | Meaning |
|---|---|
| `off` | The check is never reported. |
| `warn` | The issue is reported as a warning; it does not fail `pactole check` unless `--strict` is passed. |
| `error` | The issue is reported as an error and fails `pactole check`. |

| Key | Default | Controls |
|---|---|---|
| `payee` | `error` | A transaction whose payee has no `payee` declaration (`payee-not-declared`). |
| `unused` | `warn` | A declaration nothing ever uses: `account-unused`, `commodity-unused` and `payee-unused`. |
| `config` | `warn` | An account, payee, commodity or account root named by this configuration but not declared or used by the journal. |
| `account-unused` | `warn` | An opened account that no transaction or balance assertion uses. Overrides `unused` for accounts. |
| `commodity-unused` | `warn` | A declared commodity that no amount, price or account restriction uses. Overrides `unused` for commodities. |
| `payee-unused` | `warn` | A declared payee that no transaction uses. Overrides `unused` for payees. |
| `tag-not-active` | `warn` | A `poptag` that removes a tag which is not active. |
| `unclassified` | `warn` | A posting uses one of the accounts listed in `unclassified_accounts`. |

`unclassified_accounts` is a list of account names. Each configured account
also covers its subaccounts, so `Expenses:ToReview` matches
`Expenses:ToReview:Food`. The accounts are also checked by the `config`
validation against the journal's `open` declarations.

```toml
[validation]
payee = "warn"
unused = "off"
config = "warn"
tag-not-active = "warn"
# unclassified = "warn"
# unclassified_accounts = ["Expenses:ToReview"]
# Individual levels override their group setting:
# account-unused = "off"
```

Every other business check — account lifecycles, declared commodities,
balancing, balance assertions — is always an error.

A single lint can also be disabled for the directive immediately following a
comment:

```pactole
; pactole[allow(account-unused)]
2026-01-01 open Assets:FutureProject
```

Local `allow` comments apply only to configurable lints; they cannot suppress
syntax, include, analysis or accounting errors.

The `config` check cross-checks references such as `import.bank_account`,
`import.default_counter_account`, import rules, report account roots and
uncategorized accounts against the journal. Set it to `off` when a
configuration is intentionally shared by journals with different
declarations, or to `error` to make mismatches blocking. The LSP reports these
diagnostics on the corresponding `pactole.toml` value.

See [Diagnostics and project analysis](/reference/diagnostics/) for the full
list of codes.

## `[format]`

The options of the canonical formatter.

| Key | Default | Meaning |
|---|---|---|
| `posting_width` | `50` | The column at which posting amounts are aligned. |
| `default_decimal_places` | `2` | Minimum number of decimal places printed for amounts. |
| `[format.currencies]` | `{}` | Per-commodity decimal-place overrides. |

```toml
[format]
posting_width = 60
default_decimal_places = 2

[format.currencies]
EUR = 2
JPY = 0
```

See [Format a ledger](/how-to/format-a-ledger/).

## `[reports]`

The account roots the reports use to classify accounts. Each key is a list of
root names: the first `:`-separated segment of an account. The balance sheet
matches them exactly and case-sensitively.

| Key | Default | Root of |
|---|---|---|
| `assets` | `["Assets"]` | Asset accounts |
| `liabilities` | `["Liabilities"]` | Liability accounts |
| `equity` | `["Equity"]` | Equity accounts |
| `income` | `["Income"]` | Income accounts |
| `expenses` | `["Expenses"]` | Expense accounts |
| `uncategorized` | Not set | Accounts used for uncategorized expense transactions (exact account or subaccounts) |
| `currency` | Not set | Reference commodity of the web dashboard, which values its summaries in it. It must be declared by the journal |

A key left out keeps its default, so a journal only has to configure the
convention it actually uses. An account whose root matches no list is reported
in an `Unclassified` section by `pactole balance` instead of being dropped. The
same roots are used by `pactole income` to classify income and expense
accounts. `pactole expenses --uncategorized` uses the configured account list;
when omitted, it falls back to `[import] default_counter_account` if present.

```toml
[reports]
assets = ["Actifs"]
liabilities = ["Passif"]
equity = ["Capitaux"]
income = ["Revenus"]
expenses = ["Depenses", "Impots"]
uncategorized = ["Depenses:A-Revoir"]
currency = "EUR"
```

Each key replaces the whole list: the lists are not unioned across layers. See
[`pactole balance`](/reference/cli/#pactole-balance).

## `[declaration]`

The files an editor front-end should insert new declarations into, instead of
the document being edited.

| Key | Receives |
|---|---|
| `payees` | New `payee "..."` declarations. |
| `accounts` | New `DATE open ACCOUNT` declarations. |
| `commodities` | New `DATE commodity COMMODITY` declarations. |

```toml
[declaration]
payees = "payees.pactole"
accounts = "accounts.pactole"
commodities = "commodities.pactole"
```

A relative path is resolved against the directory of the journal, exactly like
an `include`. The language server only uses a declaration file when it is
actually reachable from the root journal through an `include`; otherwise the
declaration is inserted into the current document. The server never creates
the file and never adds the `include` itself.

This section only affects the language server: the CLI never writes to a
ledger.

## `[import]`

The settings of the bank statement import (`pactole import-ofx`). The command
fails with a clear message when no layer defines this section.

| Key | Meaning |
|---|---|
| `bank_account` | The Pactole account the statement is imported into (e.g. `Assets:Bank`). Required. |
| `currency` | The fallback commodity, used when a source transaction carries no currency of its own. |
| `default_counter_account` | The counter account of the transactions that no rule matches (e.g. `Expenses:To-Be-Classified`). Required. |
| `accounts` | A table mapping a source account identifier (for OFX, the statement's `ACCTID`) to a Pactole account. |
| `payee_metadata_key` | Optional metadata key under which the original source payee is preserved, even when a rule replaces the displayed payee. |
| `no_imported_payee` | When `true`, do not preserve the source payee in transaction metadata. The `import-ofx --no-imported-payee` flag overrides this setting for one run. |
| `omit_negative_amount` | When `true`, omit the negative posting amount and let Pactole infer it from the positive posting. The `import-ofx --omit-negative-amount` flag overrides this setting for one run. |
| `date_field` | Ordered OFX fields used as the primary transaction date: `posted` (`DTPOSTED`), `user` (`DTUSER`) or `available` (`DTAVAIL`). Defaults to `["posted"]`; the first field present is used. |
| `effective_date_field` | Optional ordered OFX fields used as the transaction's effective date. If omitted, no effective date is imported. If none of the configured fields is present, the effective date is left empty. |

```toml
[import]
bank_account = "Assets:Checking"
currency = "EUR"
default_counter_account = "Expenses:ToBeClassified"
date_field = ["user", "posted"]
effective_date_field = ["available", "user"]

[import.accounts]
"00012345678" = "Assets:Checking"
```

A transaction whose source account is absent from `accounts` is posted to
`bank_account`, with a warning when the table exists but does not cover it.

The date fields are tried from left to right. `date_field` controls the date
before the optional `=` in the generated transaction, while
`effective_date_field` controls the date after it. A missing primary date is an
import error; a missing effective date is ignored.

### `[[import.rules]]`

Rules categorize the imported transactions. They are evaluated in order and
**every matching rule is applied**. A rule may replace the payee seen by later
rules; the last matching rule that defines `counter_account` wins. A
transaction matched by no rule uses `default_counter_account`.

| Key | Meaning |
|---|---|
| `counter_account` | Optional Pactole account to post the opposite side to. If omitted, the account selected by earlier rules (or the default account) is preserved. |
| `payee_contains` | Matches, case-insensitively, a substring of the source payee or name. |
| `payee_in` | Matches the source payee exactly against a case-insensitive list. |
| `payee_regex` | Matches the source payee with a case-insensitive regular expression. |
| `memo_contains` | Matches, case-insensitively, a substring of the source memo. |
| `memo_in` | Matches the source memo exactly against a case-insensitive list. |
| `memo_regex` | Matches the source memo with a case-insensitive regular expression. |
| `trntype` | Matches the source transaction type exactly, case-insensitively (e.g. `DEBIT`, `POS`, `XFER`). |
| `trntype_in` | Matches the source transaction type against a case-insensitive list. |
| `account` | Matches the source account identifier, such as an OFX `ACCTID`. |
| `direction` | Matches the direction of the movement: `debit` (money leaving the account) or `credit` (money entering it). |
| `payee` | The fixed canonical payee to use from this rule onward instead of the current payee. |

All criteria are optional, and a rule with no criterion at all matches every
transaction — useful as a catch-all placed after the more specific rules.

```toml
[[import.rules]]
payee_contains = "carrefour"
counter_account = "Expenses:Groceries"
payee = "Carrefour"

[[import.rules]]
payee_regex = "^(carrefour|auchan)"
memo_in = ["Courses", "Alimentation"]
counter_account = "Expenses:Groceries"

[[import.rules]]
trntype = "POS"
counter_account = "Expenses:Groceries"

[[import.rules]]
counter_account = "Expenses:ToBeClassified"
```

See [Import an OFX bank statement](/how-to/import-ofx-bank-statement/).

## A complete example

```toml
# The global layer: ~/.config/pactole/pactole.toml
[validation]
payee = "warn"
unused = "warn"

[format]
posting_width = 50

[import]
bank_account = "Assets:Checking"
currency = "EUR"
default_counter_account = "Expenses:ToBeClassified"
```

```toml
# The project layer: ./pactole.toml, next to the journal
[validation]
unused = "off"

[declaration]
payees = "payees.pactole"
accounts = "accounts.pactole"
```

The resolved configuration is the global one, overridden by the project one:
the payee check is a warning, the unused-declaration checks are off, and the
declaration files are the ones of the project layer.

## The language server's own options

The language server reads the same files as the CLI, but it also accepts
overrides in the `initializationOptions` of the `initialize` request:

| Option | Meaning |
|---|---|
| `journal_file` | The path to the root `.pactole` journal, resolved against the workspace root. |
| `validation` | A single level (`"off"`, `"warn"` or `"error"`) applied to every configurable check, or a table (`{ "payee": ..., "unused": ... }`) setting them one by one. |
| `format` | A table of LSP formatter overrides. It currently supports `posting_width`. |

```json
{
  "journal_file": "main.pactole",
  "validation": { "payee": "warn" },
  "format": { "posting_width": 60 }
}
```

Formatter precedence is, from lowest to highest: the default formatter
settings, the global `pactole.toml`, the project `pactole.toml`, then
`initializationOptions.format`.

See [Use the Pactole language server](/how-to/use-the-lsp/).

## Related

- [Command-line interface](/reference/cli/) — the commands that read this configuration.
- [Diagnostics and project analysis](/reference/diagnostics/) — what each severity means.
