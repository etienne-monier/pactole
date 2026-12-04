# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0] - 2026-12-04

### Changed

- **Date handling:** migrated the public date model from the unmaintained
  `chrono` crate to `jiff`, with strict `YYYY-MM-DD` parsing shared by the
  parser and frontends. The workspace version is now `0.5.0`.

### Added

- **Small screens and dark charts:** the top bar moves its secondary actions
  into a menu, the filters collapse behind a summary of the active ones with
  removable chips, the register becomes a list, the dashboard calendar covers
  four months, chart heights adapt and horizontal charts size to their rows.
  Chart axes show abbreviated amounts and charts, tooltips and the calendar
  follow the dark theme. In privacy mode, tooltips no longer reveal amounts.

- **Balance sheet and income statement overviews:** both pages now start with
  key figures and charts built from the server's exact results: net worth, its
  change and twelve-month curve and the largest asset and liability accounts
  for the balance sheet; income, expenses, savings rate, monthly cash flow and
  the largest income and expense lines for the income statement. Selecting a
  month restricts the income statement to it. The equity and section
  composition bar charts are removed.

- **Household dashboard:** the web dashboard now shows, in one reference
  currency, key figures with sparklines (net worth and its monthly change,
  income, expenses, savings and savings rate) for the current or previous
  month, a twelve-month cash-flow chart linking to the month's expenses, net
  worth over time, spending by category and top payees, asset account
  balances, recent movements and a collapsed daily spending calendar. The
  browser no longer adds amounts itself.

- **Cash-flow, net-worth and settings endpoints:** `GET /api/v1/cash-flow`
  returns the income, expenses, balance and savings rate of every month of a
  period; `GET /api/v1/net-worth` returns assets, liabilities, net worth and
  its change at several dates; `GET /api/v1/settings` returns the reference
  currency and the account roots of `pactole.toml`.

- **Reference currency:** `[reports] currency` sets the commodity the web
  dashboard values its summaries in. It is checked against the journal
  declarations and offered by the LSP configuration completion.

- **Accounts endpoint:** `GET /api/v1/accounts` lists every account opened in
  the journal with its opening and closing dates. The web register uses it to
  suggest every declared account and its parents.

- **Daily activity endpoint and dashboard:** `GET /api/v1/daily-flow` returns
  the exact daily income, expenses and net result of a period, optionally
  valued in one commodity. The web dashboard uses it for a twelve-month
  monthly result chart, a daily activity calendar, the top earning and
  spending days and clickable day details, next to the top spending areas.

- **Register link and reference filters:** `pactole register` and the web
  register endpoint can now filter transactions by exact `^link` or external
  `(reference)`. Register text and JSON results expose the transaction links
  and reference used for matching.

- **Currency-aware amount formatting:** the formatter and imported
  transactions now apply a configurable minimum number of decimal places per
  currency through `[format].default_decimal_places` and
  `[format.currencies]`. Existing precision is preserved and values are never
  silently rounded or truncated. The setting is also available to the CLI,
  LSP and web interface.

- **Per-diagnostic validation severity:** `account-unused`,
  `commodity-unused`, `payee-unused` and `tag-not-active` can now be
  configured independently in `[validation]`, in addition to the grouped
  validation levels.

- **Configuration completion (LSP):** added completion for tracked global and
  project `pactole.toml` files. The server offers configuration sections and
  keys, validation levels, journal accounts, payees, commodities and report
  account roots, including incomplete TOML values and array elements.

- **Configuration reference diagnostics:** `pactole check` and the LSP now
  cross-check account, payee, commodity and report-root references from
  `pactole.toml` against the journal. The checks default to warnings and can
  be configured with `[validation] config = "off" | "warn" | "error"`; LSP
  diagnostics point at the corresponding TOML value.

- **OFX closing balance display:** `pactole import-ofx` now prints the raw
  `LEDGERBAL` amount and date on stderr, using the configured account mapping
  or the source account identifier when no mapping exists.

- **Web boundary verification (roadmap 5.4):** added HTTP integration coverage
  for the report API using the realistic journal fixtures, including clean,
  partial, malformed and missing-include projects, structured API errors and
  multi-commodity valuation. A CLI/API parity test verifies that web balance
  results agree with the corresponding CLI JSON report.

- **Web interface (roadmap 5.3):** replaced the bundled shell with a Vuetify
  interface written in Vue 3 and TypeScript. It provides a dashboard with
  current balances and month-to-date results, balance sheet, income statement,
  expenses (including period comparison), register and diagnostics views,
  balance-history and comparison charts with exact-value table fallbacks, URL-
  preserved filters, English/French locales and light/dark themes. The built
  bundle is embedded in `pactole-web`, so Node.js is not required at runtime;
  a CI job type-checks, tests and rebuilds it to keep the committed assets in
  sync.

- **Web reports MVP server (roadmap 5.2):** added the generic `pactole-web`
  HTTP adapter and `pactole serve`, exposing the versioned capabilities,
  balance, income, expenses, register and diagnostics endpoints. The local
  server binds to `127.0.0.1:3000` by default, reloads the filesystem project
  for each request, serves bundled frontend assets, and remains read-only.

- **Web API contract (roadmap 5.1):** documented the read-only `/api/v1`
  contract for capabilities, balance, income, expenses, register and
  diagnostics. The contract defines exact decimal JSON values, report and
  diagnostic envelopes, structured HTTP errors, project-relative source
  identifiers, versioning rules and the constraints that the web adapter must
  preserve from `pactole-app`.

- **Shared application boundary (roadmap 4.1):** added the
  `pactole-app` crate with transport-independent report queries and results for
  balance, income, expenses, register and diagnostics. It defines the
  `LedgerReader` backend port, validated ledger snapshots, structured
  application errors, backend capabilities and backend-independent
  diagnostics. The existing CLI and filesystem backend are not migrated yet;
  that work belongs to roadmap 4.2.

- **Filesystem application adapter (roadmap 4.2):** added
  `FsLedgerReader`, which adapts the include-aware filesystem analysis and its
  positioned diagnostics to `pactole-app`. The balance, income, expenses,
  register and check commands now use the shared application service while
  preserving their existing output formats and exit behavior.

- **Writing contract (roadmap 4.3):** defined the future `LedgerWriter` and
  `WritableApplication` boundaries, transaction write requests, opaque entry
  identities and revisions, validation/conflict policies, atomic-write errors
  and write results. No concrete backend or CLI writing operation is enabled;
  writes remain unavailable until a backend can provide the required
  validation, conflict and atomicity guarantees.

- **Source-order tag contexts (roadmap 3.4):** added the non-dated `pushtag`
  and `poptag` directives. Active tags are inherited across the flattened
  include graph, combined with explicit transaction tags, and kept out of the
  core domain as source-level syntax. Removing an inactive tag is a warning,
  promoted to a failure by `pactole check --strict`.

- **LSP formatting:** `pactole-lsp` now supports full-document
  `textDocument/formatting`, using the canonical formatter and the layered
  `[format]` configuration. Clients can override `posting_width` through
  `initializationOptions.format`.

- **Toolchain multi-currency follow-through (roadmap 2.6):** OFX imports now
  honor transaction-level `CURRENCY` values while keeping `TRNAMT` in the
  statement currency for `ORIGCURRENCY`, with `CURDEF` as the fallback. Report
  valuation continues to apply the journal's dated prices. Account hovers show
  validated balances separately for every commodity. `open` commodity
  restrictions continue to apply to the recorded posting amount, while the
  commodity of `@`/`@@` remains a transaction-balancing weight rather than an
  account holding.

- **Valued reports (roadmap 2.5):** `pactole balance`, `income`, `expenses`
  and `register` now accept `--convert-to` and `--at`. Valuation uses the latest
  direct market quote on or before the requested date; inverse and multi-step
  conversions are not inferred. Reports expose their valuation currency/date,
  used prices and missing conversions in text, JSON and CSV. Missing prices
  retain the original commodity, and omitting `--convert-to` preserves the
  existing per-commodity view. `register --format json` keeps its array shape
  without conversion and returns `entries` plus `valuation` when converted.
  Expense comparisons use a shared valuation date and retain provenance for
  each period. Inexact conversions fail rather than silently rounding. The
  public report structs and `ReportError` also gain fields/variants, so this is
  source-breaking for downstream struct literals and exhaustive error matches.

- **Converted transaction balancing (roadmap 2.4):** posting `@`/`@@`
  annotations now determine transaction-balancing weights while recorded
  amounts and account balances remain in their original commodities. Weights
  balance exactly per commodity with no implicit rounding or transaction
  tolerance; market prices are never used for balancing. Multi-commodity
  imbalances and weights that cannot be represented exactly have dedicated
  diagnostics.

- **Market-price directive (roadmap 2.2):** `DATE price BASE RATE QUOTE` adds
  dated, directed market quotes to the domain model. Quotes are validated
  against commodity declaration dates; conflicting values for the same pair
  and day and non-positive rates are errors. Identical repeated quotes are
  allowed. The canonical formatter and LSP now support price directives,
  including commodity completion/navigation and quote hover. Prices do not
  affect transaction balancing or account balances.

- **Posting transaction-cost annotations (roadmap 2.3):** postings now accept
  `@ UNIT_PRICE COMMODITY` and `@@ TOTAL_PRICE COMMODITY`. The domain model
  retains the exact written amount and form; `@@` is accepted even when its
  derived unit cost is not exactly representable. Annotations require an
  explicit non-zero amount and a positive cost. The canonical formatter, serializer
  and LSP commodity completion/navigation understand the annotations. Converted
  weights are applied to transaction balancing as described above.

- **OFX import verbose info:** `pactole import-ofx` now has a `--verbose` flag to
  return more information about skipped transactions (including source file path)

### Changed

- **Transaction-cost exactness:** `@` products that require rounding are now
  rejected rather than silently accepted by `Decimal` multiplication. Use `@@`
  when the exact total is representable but its equivalent unit cost is
  repeating. `transaction-cost-inconsistent` now covers a unit-cost total that
  is not exactly representable as a `Decimal`.

### Documentation

- **Multi-currency model (roadmap 2.1):** `GRAMMAR.md` now specifies amounts,
  transaction costs (`TransactionCost`), dated market prices and derived
  report values as separate concepts. Transaction costs affect balancing;
  market prices are for report valuation only. Converted transactions balance
  exactly without implicit rounding or tolerance, and reports flag missing
  direct prices while retaining unconverted amounts. Commodity kinds and lot
  cost-basis tracking remain out of scope.

### Fixed

- **Undeclared payees and inferred amounts:** a transaction whose payee is not
  declared (`[validation] payee = "warn"`) is now still balanced, so its
  omitted posting amount is inferred and shown by the register instead of being
  empty. It also counts in the running balances used by `balance` assertions.

- **`pactole.toml` completion in Zed:** the Zed extension now attaches
  `pactole-lsp` to TOML files, so payees and accounts are suggested in
  `pactole.toml` next to Taplo's schema completion. The server only serves the
  tracked `pactole.toml` (completion and configuration reload, never journal
  analysis or formatting) and ignores every other TOML file. Completion also
  follows multi-line arrays and inline tables, suggests accounts for
  `[validation] unclassified_accounts` and replaces the rest of a value after
  the cursor.

- **Web expense charts:** without a depth, the account chart no longer draws
  each parent account next to its sub-accounts (which counted the same
  amounts several times); the charts use accounts at level 2 while the table
  keeps every level. The monthly chart keeps the calendar order and shows the
  year when the period spans several years, the chart subtitle follows the
  applied grouping, and the period comparison is drawn as grouped bars.

- **Web register account filter:** income and expense accounts, accounts with
  a zero balance and closed accounts can be selected again.

- **Web chart tooltips:** tooltips are no longer clipped by their card. They
  stay positioned within the chart, are rendered outside the card and wrap
  long labels on narrow screens.

- **CLI broken-pipe handling:** commands that write reports to stdout now exit
  cleanly when a downstream command closes the pipe, instead of panicking with
  a `Broken pipe` error.

- **LSP tag completion:** tags activated by `pushtag` and `poptag` are now
  included in completion suggestions.

- **Editor include-path completion:** the language server no longer keeps the
  typed path or duplicates the closing quote when completing an `include`
  path. It proposes subdirectories with a trailing `/`, follows a typed
  directory prefix, and never offers the current document as its own include.

## [0.4.0] - 2026-10-25

### Added

- **CLI output improvements (roadmap 1.5):** `pactole check --format json`
  emits structured diagnostics, and `pactole register --format json` emits
  exact decimal amounts as strings. The new `pactole graph` command displays
  include edges, cycles, repeated targets and unreachable `.pactole` files
  (scanned recursively from the root journal's directory by default, or from
  `--scan`). Existing report commands retain their text, JSON and CSV formats;
  default text output remains unchanged.
- **Spending breakdowns (roadmap 1.4):** `pactole expenses` groups expense
  postings by account, payee, tag or calendar month, preserving each
  commodity's signed amounts. `--uncategorized` adds transaction lines for
  accounts configured through `[reports].uncategorized` (or, when omitted,
  `[import].default_counter_account`), and `--inactive` lists expense accounts
  open during the selected period with no postings. `--compare previous` or
  `--compare-from`/`--compare-to` compares equal-length periods; complete
  calendar-month periods are compared by month count, other periods by day
  count. `--diff percent` computes the percentage against the previous period;
  `--reverse-diff` switches to `previous − current`. Text, JSON and CSV
  comparison renderings are supported.
- **Actual Budget migration:** `pactole import-actual` now performs a
  one-shot migration from an Actual Budget SQLite database. It accepts all
  migration settings through CLI options, generates account, commodity and
  payee declarations, creates an explicit opening transaction against an
  equity account, preserves optional source payees as metadata, handles split
  transactions as multi-posting entries, and converts linked transfers into
  balanced double-entry transactions. Actual `contains`, regular-expression
  `matches` and `oneOf` rules are supported.
- **Extended OFX import rules:** `[import.rules]` now supports `payee_in`,
  `memo_in`, `trntype_in`, `payee_regex`, `memo_regex` and `account` criteria.
  Rules can also preserve the original source payee through the global
  `[import].payee_metadata_key` setting. Regular expressions are compiled and
  validated before importing.
- **Income statement (roadmap 1.3):** `pactole_core` gained `income_statement` and `IncomeGrouping` to build period reports over validated journals. Income and expenses are classified by account root through `[reports]`, shown as positive amounts, and the report total is the net result (`income − expenses`) per commodity. Grouping by account (`Exact`/`Depth`/`Full`), payee or tag is supported; a transaction with several tags is counted under each tag, untagged transactions appear as `(untagged)` and lines may sum above the section subtotal (subtotals and the net result are computed from exact amounts). Amounts are never converted implicitly. `Report` gained an optional `total_label` used by renderers. `pactole income <file> [--from <date>] [--to <date>] [--by account|payee|tag] [--format <text|json|csv>] [--depth <n>]` defaults `--to` to today and `--from` to January 1 of that year, rejects inverted periods, and forbids `--depth` with `--by payee|tag`. The CLI, README and reference docs were updated.
- **Balance sheet (roadmap 1.2):** `pactole_core` gained a sectioned report model (`ReportSection`, `AccountClassification`, `balance_sheet`) that builds a balance sheet from a validated journal. Accounts are grouped by root into Assets/Liabilities/Equity/Income/Expenses (configurable via `[reports]`), liabilities and equity are shown with a positive sign, income and expenses are closed into equity as an `Unclosed result` line when non-zero, and unknown roots go to an `Unclassified` section. `AccountBalances` can now be built from a journal (`from_journal`) and iterated (`iter()`); `Amounts::negate()` supports sign flips. The JSON output includes `sections`, the CSV output adds a `section` column and `subtotal`/`line` kinds. `pactole balance <file> [--date <date>] [--format <text|json|csv>] [--depth <n>]` prints the sheet with the same layering as other commands, defaulting the date to today and folding at the full hierarchy. The example journal now ships a `pactole.toml` mapping its French roots to `[reports]`, and the reference docs cover the new command and configuration section.
- Partial analyses: business validation now survives a broken file. When a
  directive cannot be lowered (or a chunk of source cannot be parsed), the
  checks that do not depend on the missing content are still reported, and
  the ones that do are suppressed instead of losing every business
  diagnostic. The two axes of the uncertainty are the *declaration* axis (the
  names whose `open`/`commodity`/`payee` declaration may be missing) and the
  *usage* axis (the names the missing content may have used).
- `pactole_core::MissingData` describes what a journal may be missing. The
  new `validate_journal_all_with` and `unused_declarations_with` validate a
  possibly incomplete journal; `validate_journal_all` and
  `unused_declarations` keep validating complete journals.
- `pactole_storage_fs::AnalyzedProject::is_partial()` and `::partial()`
  expose the result explicitly, through the new `PartialAnalysis` type
  (the aggregate uncertainty and the per-file `FileLoss` breakdown).
- A new `analysis-incomplete` diagnostic code (a warning, with the new
  `analysis` diagnostic origin) reports that part of a project could not be
  analyzed, and that some of the checks depending on it were skipped.
- `pactole-lsp` now reports its name and version: `pactole-lsp --version`
  prints `pactole-lsp <version>`, and the server announces the same in its
  `initialize` response (`serverInfo`), so editors can display it in their
  language server log. The `--stdio` flag is accepted and ignored, so
  editor configurations passing `args = ["--stdio"]` keep working.
- `pactole_core::DiagnosticCode` is the new stable catalogue of every Pactole
  diagnostic code (syntax, lowering, include and business). `as_str()` defines
  the text printed by the CLI and published by the LSP, `parse()` reads a code
  back, `ALL` lists the catalogue, and `ValidationError::code()` maps each
  business error onto it. `pactole-storage-fs` re-exports the enum.
- Two realistic example projects now live under `fixtures/`:
  `fixtures/journal` (a valid, canonical, multi-file ledger in EUR and USD)
  and `fixtures/journal-partial` (a broken file next to valid ones). The
  integration tests of `pactole-storage-fs`, `pactole-cli` and `pactole-lsp`
  use them as end-to-end fixtures, and a documentation page walks through the
  working one.
- `proptest` property tests pin the contracts that hand-written examples
  cannot: transaction balancing and auto-balancing are order-independent and
  agree between `validate_journal` and `validate_journal_all`; the canonical
  formatter accepts every valid layout, is idempotent, preserves the lowered
  entries and emits diagnostic-free text; `format_transactions` round-trips
  through the parser and is already canonical; and the byte-offset to UTF-16
  conversions are exact for arbitrary text, including non-BMP characters.
- The LSP test suite now drives a real `pactole-lsp` process over stdio with
  a project served entirely from in-memory buffers, and checks that a
  diagnostic on a non-ASCII payee is published with UTF-16 columns (and that
  dropping a file from the project clears its diagnostics).

### Fixed

- A top-level comment is no longer counted as a lost directive: a file that
  starts with (or only contains) comments is not reported as partially
  analyzed, and `pactole check` no longer prints a spurious
  `analysis-incomplete` warning for it.
- `format_transactions` (and therefore `pactole import-ofx`) now aligns every
  posting amount on its own line instead of measuring the whole output
  printed so far, so its output is canonical and `pactole fmt` is a no-op on
  it.

### Documentation

- The documentation site gained a **configuration reference**
  (`/reference/configuration/`) consolidating the whole `pactole.toml` schema:
  the layers and their discovery order, the merge semantics, and the
  `[validation]`, `[format]`, `[declaration]` and `[import]` sections.
- The **diagnostics reference** now lists every diagnostic code
  (`syntax-error`, `lowering-error`, the business codes and the include codes)
  with its default severity and its meaning.
- The **differences from Beancount** page now contrasts the default status
  (`?` in Pactole, `*` in Beancount), the unsupported `commodity` label, the
  unsupported `open` booking metadata, and the `payee:`/`narration:` metadata
  that silently becomes free-form metadata when migrating a Beancount journal.
- The documentation site gained a tutorial walking through the repository's
  **complete example journal** (`/tutorials/example-journal/`): its file
  layout, its declarations, its transactions and balance assertions, the
  commands to run on it, and the partially-broken sibling project.
- `AGENTS.md` is now the single architecture reference: it documents the
  public API of every crate, and the orphaned `ARCHITECTURE.md` (and the links
  to it) has been removed.

### Changed

- A project with a broken file no longer loses every business diagnostic: the
  reliable entries of the other files are still validated, and only the checks
  whose outcome depends on the missing content are suppressed.
- Two integration tests now guard the documentation against drift:
  `pactole-cli`'s `docs_sync` compares the CLI surface with the reference and
  the README, and `pactole-storage-fs`'s `workspace_docs_sync` compares the
  directives, the diagnostic codes and the public API with the documentation.
  They are skipped when the repository's markdown files are not available.
- `pactole_storage_fs::Diagnostic::code` is now a non-optional
  `DiagnosticCode` instead of an `Option<String>`: every diagnostic is
  produced from the catalogue, and only the CLI and the LSP turn a code into
  text. The printed and published strings are unchanged.

## [0.3.0] - 2026-10-21

### Added

- Unused declarations are now reported: an `open`ed account that no
  transaction nor balance assertion uses (merely `close`ing it does not
  count as a use), a `commodity` that no amount uses (and no `open`
  restricts an account to), and a `payee` that no transaction uses each
  produce an `account-unused`, `commodity-unused` or `payee-unused`
  diagnostic pointing at the declared name itself. The detection lives in
  the new `pactole_core::unused_declarations`, which only reports and never
  fails a journal.
- The severity of those unused-declaration diagnostics is configurable with
  the new `[validation] unused` key of `pactole.toml` (`off`, `warn` or
  `error`, default `warn`): by default they show up as warnings in
  `pactole check` and in the language server, and only block under
  `--strict` (or when raised to `error`). The LSP accepts the same key
  through its `validation` `initializationOptions`, either as a single
  level applied to every configurable check or as a
  `{ "payee": ..., "unused": ... }` table.
- Unified `pactole.toml` configuration, resolved by the new
  `pactole-config` crate: a global layer
  (`~/.config/pactole/pactole.toml`, or `$XDG_CONFIG_HOME/pactole/`), a
   project layer (next to the journal), and in-memory overrides (the CLI's
   root `--config` flag, and the LSP's `initializationOptions`).
  It carries `[validation]`, `[format]` and `[import]` sections; unknown keys
  are rejected so typos fail loudly.
- Configurable validation severity: `[validation] payee = "warn"` reports
  transactions with an undeclared payee as warnings instead of errors (soft migration from
  Beancount), while every other business check stays an error. `pactole check
  --strict` still fails on warnings. The `off` level suppresses undeclared
  payee diagnostics.
- `pactole init` now creates a project `pactole.toml` next to the ledger
  (`--global` writes it into the user configuration directory instead).
- The language server reads the same layered configuration files as the CLI
  and accepts a `validation` `initializationOptions` key (a
  `"warn"`/`"error"` string applied to every configurable check, or a
  `{ "payee": ..., "unused": ... }` table); broken
  configuration files are logged and ignored instead of failing `initialize`.
- OFX import supports several bank accounts: map each statement account
  identifier (OFX `ACCTID`) to its Pactole account in an `[import.accounts]`
  table of `pactole.toml`, or override everything for one run with
  `pactole import-ofx --account <ACCOUNT>`. A statement account absent from
  the mapping falls back to `bank_account` with a warning.
- OFX import decodes source bytes according to the encoding declared by the
  document (OFX header `ENCODING`/`CHARSET` fields or XML declaration), falling
  back to UTF-8 and then windows-1252, so statements in legacy code pages such
  as windows-1252 import their accented text correctly.
- OFX import reads the banking transactions of investment statements
  (`INVSTMTMSGSRSV1`).
- The language server turns its business diagnostics into quick fixes: an
  undeclared payee, a not-yet-open account or an undeclared commodity can be
  declared straight from the diagnostic, inserted above the offending
  transaction — or into the declaration files configured by the new
  `[declaration]` section of `pactole.toml` (`payees`, `accounts`,
  `commodities`) when those files are reachable from the journal.
- The language server supports navigation: `textDocument/definition` jumps
  from an account, payee or commodity use to its declaration (and from an
  `include` path to the included file), and `textDocument/references` lists
  every occurrence of the symbol across the include graph of `journal_file`
  (or of the current document when none is configured).
- The language server supports renaming accounts and payees:
  `textDocument/prepareRename` offers the renameable range, and
  `textDocument/rename` edits every occurrence across the same include graph
  (payee edits keep the surrounding quotes). An invalid new name, or one that
  would create a duplicate `open` or `payee` declaration, is rejected with an
  error before anything is applied, as are a payee occurrence in an
  unterminated string and a rename when a configured `journal_file` cannot be
  analyzed.

### Changed

- OFX import rules are now written as `[[import.rules]]` inside `pactole.toml`
  instead of `[[rules]]` in a dedicated file.
- The minimum supported Rust version is now 1.90, which `tree-sitter` 0.27
  requires. The CI builds and tests the workspace with that toolchain to keep
  the advertised minimum honest.
- The version of every crate of the workspace now comes from a single place,
  the workspace manifest, and the crates depend on each other through the
  workspace dependencies. Local builds always use the crates of the workspace,
  while the published crates require the matching versions from crates.io.
- The CI now checks that the whole workspace can be published
  (`cargo publish --workspace --dry-run`), and that the `Cargo.lock` stays in
  sync with the manifests.

### Removed

- The standalone `format.toml` and `import-ofx.toml` configuration files:
  all configuration moved to the single `pactole.toml`, with no fallback.

### Fixed

- OFX statements whose `BANKACCTFROM` carries an `ACCTKEY` no longer import an
  empty transaction list.
- OFX SGML statements keep non-ASCII text (payee, narration) intact instead of
  corrupting multi-byte UTF-8 characters.
- OFX import fails with an explicit error when a statement clearly contains
  transactions but none can be read, instead of importing nothing silently.
- `pactole import-ofx --into` detects already-imported FITIDs through the
  `include` directives of the target journal, so re-importing into a split
  journal no longer duplicates transactions.

## [0.2.0] - 2026-10-16

### Added

- Plain-text, double-entry accounting journal format defined by
  `GRAMMAR.md`.
- Tree-sitter grammar, generated parser, Rust bindings, and editor highlight
  queries for `.pactole` files.
- Core accounting domain models for journals, entries, transactions, postings,
  amounts, balances, accounts, commodities, payees, metadata, and tags.
- Domain validation for transaction balancing, account lifecycles, declared
  commodities, declared payees, and chronological ordering.
- Register reports with account, date, payee, narration, status, and tag
  filters.
- Tolerant syntax analysis with positioned spans and syntax diagnostics.
- Filesystem storage with recursive `include` resolution and canonical
  formatting.
- Positioned, directive-by-directive analysis that continues after invalid
  directives.
- Multi-file analysis through an abstract source loader, including support for
  in-memory source buffers and include-cycle reporting.
- `pactole` CLI commands for parsing, checking, formatting, and register
  reports.
- `pactole init` command to create a starter ledger.
- `pactole completions <shell>` command to generate shell completion scripts.
- Right-aligned amounts in `pactole fmt`, with a configurable alignment
  column.
- OFX/QFX import support for SGML 1.x and XML 2.x statements.
- Import rules for mapping external records to balanced Pactole transactions,
  including FITID-based idempotence.
- Minimal stdio LSP server with full-document synchronization and diagnostics
  for open files and included files.
- LSP completion for directives, accounts, payees, commodities, tags, links,
  include paths, and dates.
- LSP hover information for accounts, payees, commodities, tags, and links.
- LSP quick fix for adding a missing date to an undated directive.
- Helix and Zed editor integration resources, including indentation,
  injection, local-variable, tag, and text-object queries where supported.

### Changed

- Business diagnostics now target the most precise available source span for
  payees, posting accounts, commodities, and balance assertions, while
  transaction-level diagnostics retain the transaction span when no posting
  index is available.
- The LSP prefers open, unsaved document buffers when resolving included files,
  and falls back to the filesystem for unopened files.
- LSP diagnostics are published per source file and stale diagnostics are
  cleared when a file leaves the analyzed include graph.
- The canonical formatter remains in `pactole-storage-fs` and is shared by
  CLI-facing formatting and transaction serialization.
- The import pipeline is separated into format parsing, format-neutral records,
  domain conversion, and output serialization so future importers can reuse the
  same rule engine.

### Fixed

- Preserve UTF-16 character positions when converting byte-based syntax spans
  to LSP ranges, including sources containing non-ASCII characters.
- Keep diagnostics available for valid directives when another directive in the
  same file cannot be lowered.
- Prevent diagnostics from remaining stale after included files are removed or
  the configured journal becomes unavailable.

## Release notes

Version `0.1.0` was published manually to reserve and connect the crates on
crates.io; `0.2.0` was the first functional release, and `0.3.0` adds the
layered `pactole.toml` configuration, the navigation and rename features of the
language server, and the OFX import fixes.

[unreleased]: https://github.com/etienne-monier/pactole/commits/develop
[0.3.0]: https://github.com/etienne-monier/pactole/releases/tag/v0.3.0
[0.2.0]: https://github.com/etienne-monier/pactole/releases/tag/v0.2.0
