# Pactole Roadmap

This roadmap describes where Pactole stands today, the product directions it
is heading towards, and the concrete tasks to implement them.

Priorities are classified as follows:

- **P0**: foundation required for product reliability;
- **P1**: high user value, to be delivered next;
- **P2**: important improvements that depend on a more stable foundation;
- **P3**: exploratory or advanced features.

Tasks are intentionally small and should ideally result in one focused PR with
targeted tests. Checked items describe the known state when this document was
written; update this list as features evolve.

This document is the single source of truth for the planned work. The
delivered history lives in `CHANGELOG.md` and in the git history, not here:
when an item ships, tick its box and record the change in the changelog.

The five product directions are described in
[Product directions](#product-directions). The implementation phases below are
ordered by dependency, not by size: a phase unlocks the next one.

---

## Where Pactole stands today

Pactole 0.3.0 is a working plain-text, double-entry accounting tool. The
foundation is in place and should be preserved:

- **A clean crate architecture** with enforced boundaries: `pactole-core` is
  pure domain logic with no I/O and no tree-sitter, `pactole-syntax` is
  purely syntactic and tolerant, `pactole-config` is a leaf crate owning the
  `pactole.toml` schema, `pactole-storage-fs` lowers a CST into domain models,
  `pactole-import` is a zero-I/O edge adapter, and the `pactole-cli` and
  `pactole-lsp` front-ends only consume the public APIs of those crates.
- **A unified project analysis**: `analyze_file_with_loader` resolves
  `include` directives, detects cycles, deduplicates diamonds, and returns
  positioned diagnostics. The CLI and the LSP share it.
- **Business validation**: account lifecycle, declared payees and commodities,
  unused declarations, transaction balancing, and balance assertions — all
  reported as positioned diagnostics with configurable severity.
- **An editor integration** with diagnostics, completion, hover, go-to-definition,
  find-references, rename, and declaration quick fixes.
- **A CLI** with `parse`, `fmt`, `check`, `register`, `init`, `import-ofx` and
  `completions`.
- **An OFX import pipeline** handling encodings, multiple accounts, and
  idempotence through FITIDs.

The main gaps, in order of impact:

1. **Reporting.** The shared reporting API, balance sheet, income statement,
   spending breakdowns and CLI renderings are now in place. The remaining work
   is to expose them through shared application and web interfaces.
2. **Multi-currency.** The domain model, prices, transaction costs and valued
   reports are now in place; further work is refinement rather than a blocker
   for the web interface.
3. **Grammar coverage.** `pad`, `note`, `document`, `custom` and string escape
   sequences are still missing.
4. **Budgeting.** Nothing exists yet, in any form.
5. **Application and web interfaces.** The reporting API and CLI are available,
   but there is not yet a shared application layer for terminal, web and future
   database front-ends.
6. **Debt in the current code.** Phase 0 is complete: a broken file no longer
   suspends business validation for the whole project, diagnostic codes are a
   typed catalogue, and the test suite pins the partial-analysis, formatting
   and editor-positioning contracts with realistic fixtures and property
   tests. The next missing foundation is the shared application layer and its
   web facade.

---

## Product directions

### 1. Multi-currency support

Pactole must be able to record a journal that mixes currencies without
lying about the balances. Today it cannot: a transaction exchanging EUR for
USD cannot balance, because balancing is per commodity and no price exists.

This direction is the deepest one, because it touches the domain model, the
grammar, the balancing rules, the reports, and the import pipeline. It is
also the one that most blocks the other directions: budgets and reports would
have to be redone once currency conversion exists.

Target model:

- a `price` directive carrying a dated conversion rate between two commodities;
- `@` (unit price) and `@@` (total price) annotations on postings;
- balancing computed on the converted weight, with explicit rounding and
  tolerance rules;
- a `Price` and `Cost` type distinct from `Amount`;
- reports able to express a report currency and a valuation date.

Deliberately out of scope: lot tracking (`{cost}`), and the notion of a
security or a market price feed.

### 2. Grammar convergence with Beancount

Pactole is inspired by Beancount but is deliberately smaller. The goal here is
not to clone Beancount: it is to remove the friction that makes migrating
from Beancount painful, one directive at a time, in order of real usage.

Each directive must arrive as a complete unit: grammar, tree-sitter
regeneration, corpus tests, lowering, canonical printing, LSP support
(hover, completion, symbols, quick fixes), and documentation.

Out of scope: `event`, `query`, `plugin`, and lot annotations.

### 3. Envelope budgeting

Budgeting is what turns an accounting tool into a daily companion. Two models
are possible, and the choice must be made before any code is written:

- **Budget over the ledger** (recommended first step): a declarative budget
  per account and period, compared against the actual spending already
  recorded. This is a report plus a directive, and it reuses the double-entry
  model as-is.
- **True envelopes** (deferred): dedicated accounts or a dedicated mechanism
  to hold funds, with transfers between envelopes and a "carried over"
  balance. This is closer to YNAB, but it either pollutes the account tree or
  requires a new accounting concept.

Recommendation: ship the first model, learn from real usage, and only then
decide whether envelopes need their own model.

### 4. Web server for reports

A web interface would make the reports pleasant to consult, and would let
charts and period comparisons live outside the terminal.

This direction is a *facade over a shared application and reporting API*, not
a product of its own. The first version is local and read-only. Later versions
may expose writing when the selected storage backend supports it. The same UI
must work with file-backed and database-backed services and must discover
backend capabilities instead of assuming that every backend is writable.

### 5. Complete the CLI reports

The CLI is the primary interface today. It should be able to answer the
questions a user actually asks: what do I have, what did I earn and spend,
where did my money go, and am I on budget.

This direction is the most visible and the cheapest, but it must be built on
a shared reporting API rather than on ad-hoc commands, so the web interface
and the budget reports can reuse it.

---

## Phase 0 — Consolidate the foundation (P0)

*Goal: make the roadmap trustworthy and the diagnostics stable before adding
features.*

### 0.1 — Refresh the project documentation

- [x] Update `differences-from-beancount.md` whenever a directive is added.
- [x] Keep the user documentation and the CLI `--help` in sync with the
  actual feature set.
- [x] Keep `AGENTS.md` aligned with the public API of the crates.

### 0.2 — Type the diagnostic codes

- [x] Introduce a `DiagnosticCode` enum in `pactole-core` (or
  `pactole-storage-fs`, depending on where the codes are produced) covering
  syntax, lowering, include, account lifecycle, payee, commodity, balancing
  and balance-assertion issues.
- [x] Convert the code to text only at the CLI and LSP boundaries.
- [x] Document the catalogue and declare the codes as a stable public API.
- [x] Replace every free-form `Option<String>` code in the tree.

### 0.3 — Support partial analyses

- [x] When a file fails to parse or to lower, still validate the reliable
  entries of the other files.
- [x] Distinguish the diagnostics that depend on the missing data and
  suppress them, instead of losing all business diagnostics.
- [x] Represent a partial analysis explicitly in the public API.
- [x] Add regression tests for a broken file next to a valid one.

### 0.4 — Strengthen the test suite

- [x] Add realistic multi-file journal fixtures (bank statements, savings,
  salary, rent, a few currencies).
- [x] Add property tests for balancing and for the idempotence of the
  canonical formatter.
- [x] Add end-to-end tests converting business diagnostics to UTF-16 LSP
  diagnostics, including non-ASCII text.
- [x] Keep `cargo fmt --check`, `cargo clippy --workspace --all-targets` and
  `cargo test --workspace` green in CI.

---

## Phase 1 — Reporting API and CLI reports (P1, v0.4)

*Goal: a shared, render-agnostic reporting layer, and the first complete
reports on top of it.*

### 1.1 — Introduce the reporting API

- [x] Define a `Period` and a reference-date abstraction (inclusive bounds).
- [x] Define result structures that do not depend on any text rendering.
- [x] Keep the commodity on every report line, and define how a multi-commodity
  total is represented.
- [x] Aggregate into parent accounts (a configurable depth, or the full prefix
  hierarchy).
- [x] Provide text, JSON and CSV renderings of the same result.
- [x] Add tests for inclusive dates, parent accounts, and multiple commodities.

*Placement: `pactole-core` (pure domain logic). The CLI and any future web
front-end only render the results.*

### 1.2 — Implement the balance sheet

- [x] Compute account balances at a given date.
- [x] Group accounts by hierarchical prefix.
- [x] Separate assets, liabilities and equity, using a documented convention
  with an explicit configuration override.
- [x] Add the `pactole balance` command, with `--date` and `--format`.
- [x] Add fixtures and compare the output against known journals.

### 1.3 — Implement the income statement

- [x] Compute income and expenses over a period.
- [x] Group by account, payee and tag.
- [x] Add `pactole income --from --to`, with `--format`.
- [x] Document the multi-commodity behaviour (per-commodity totals, no
  implicit conversion until Phase 2).

### 1.4 — Implement spending breakdowns

- [x] `pactole expenses --by account|payee|tag|month`.
- [x] Report uncategorized transactions and inactive accounts.
- [x] Compare two periods (same length, relative or absolute difference).

### 1.5 — Improve the CLI output

- [x] Add a `--format json` option to `check`, and to every report.
- [x] Add a command to display the `include` graph, and to report cycles and
  files included more than once.
- [x] Report `.pactole` files unreachable from the root journal.
- [x] Keep the text output stable for scripts and CI.

---

## Phase 2 — Multi-currency (P1, v0.5)

*Goal: a journal that mixes currencies balances correctly, and reports that can
be valued.*

### 2.1 — Specify the model first

- [x] Document the current commodity semantics precisely.
- [x] Specify `Amount`, `Price`, `TransactionCost` and `Value` as distinct
  concepts, and decide what actually goes into the domain model. Transaction
  costs are transaction-specific balancing weights, not lot cost bases; all
  commodities remain untyped.
- [x] Define the rounding and tolerance rules for a converted transaction:
  exact `Decimal` balancing, no implicit rounding or transaction tolerance.
- [x] Define the behaviour when a required price is missing: flag the missing
  conversion and retain the original per-commodity amount.
- [x] Write the specification in `GRAMMAR.md` before touching the grammar.

Lot tracking, cost basis and investment-gain reporting remain explicitly out
of scope.

### 2.2 — Add the `price` directive

- [x] Extend the grammar and regenerate the tree-sitter parser.
- [x] Lower the directive into a domain model, and print it canonically.
- [x] Validate unknown or not-yet-declared commodities, non-positive rates and
  contradictory prices for the same directed pair on the same day. Identical
  repeated quotes are allowed; historical quotes may predate first posting use
  but not commodity declarations.
- [x] Add LSP support (hover, completion, navigation).

### 2.3 — Add price annotations on postings

- [x] Support `@ unit_price` and `@@ total_price` on postings.
- [x] Infer the missing side of the price pair, as for implicit amounts.
- [x] Keep the canonical printing deterministic.

### 2.4 — Balance on converted weights

- [x] Compute the converted weight of each posting, and balance the
  transaction on it.
- [x] Report a dedicated diagnostic for an unbalanced multi-commodity
  transaction. Market prices are not used for balancing; missing market prices
  are reported during report valuation in 2.5.
- [x] Apply the documented exact-Decimal rules: no implicit rounding or
  transaction tolerance.
- [x] Keep transactions without cost annotations balanced as before, and keep
  their canonical text unchanged.

### 2.5 — Value the reports

- [x] Add a report currency and a valuation date to the reporting API.
- [x] Report the price used for each conversion, and flag missing prices.
- [x] Add `--convert-to` and `--at` to the report commands.
- [x] Keep the unconverted (per-commodity) view available.

### 2.6 — Follow through in the rest of the toolchain

- [x] Import OFX statement currencies correctly (`CURDEF`, `CURRENCY`,
  `ORIGCURRENCY`), and convert them with the journal's prices when reports are
  valued.
- [x] Show the balance of a foreign-currency account in hover.
- [x] Handle commodity restrictions in `open` directives with a price.

---

## Phase 3 — Grammar convergence with Beancount (P2, v0.6)

*Goal: remove the friction of migrating from Beancount, one directive at a
time, in order of real usage.*

Each directive is a complete unit: grammar, tree-sitter regeneration, corpus
tests, lowering, canonical printing, LSP support, documentation.

### 3.1 — Escape sequences in strings

- [ ] Allow `\"` inside a quoted string, without breaking the current
  "a string cannot contain a double quote" rule elsewhere.
- [ ] Define the escaping rules for the payee, the narration, and the
  metadata values.
- [ ] Cover the round trip in the formatter tests.

### 3.2 — `pad`

- [ ] Add the `pad` directive, with the account and the amount to pad to.
- [ ] Generate the corresponding opening entry.
- [ ] Validate the padded account and the date ordering.

### 3.3 — `note` and `document`

- [ ] Add the two directives, as purely declarative entries.
- [ ] Surface them in the LSP (document symbols, navigation).
- [ ] Keep them out of the reports.

### 3.4 — `pushtag` and `poptag`

- [x] Add the two directives, and make the tags visible in the reports.
- [x] Decide how they interact with the tags already carried by transactions.

### 3.5 — `option` and `custom`

- [ ] Add `option`, with a documented set of known keys.
- [ ] Add `custom`, as an extension point carrying structured metadata.
- [ ] Decide whether `custom` becomes the carrier for the budget directive
  (Phase 6).

### 3.6 — Explicitly out of scope

- [ ] `event`, `query`, `plugin`: rejected with an explicit diagnostic, not
  a silent parse error.

---

## Phase 4 — Shared application layer (P1, v0.5)

*Goal: provide one set of use cases for the CLI, web interface and future
database-backed front-ends, without making `pactole-core` depend on I/O or
making the web interface depend on `pactole-cli`.*

### 4.1 — Define the application boundary

- [x] Create `pactole-app` as a transport- and presentation-independent crate.
- [x] Define typed queries and results for balance, income, expenses, register
  and diagnostics.
- [x] Define structured application errors without HTTP or terminal concerns.
- [x] Define backend capabilities (`read`, `write`, `transactions`, `budgets`)
  so clients can adapt to read-only and read/write backends.

### 4.2 — Connect the file backend

- [x] Implement the file-backed service using the existing project analysis,
  configuration and reporting APIs.
- [x] Migrate CLI reports to the shared application layer without changing
  their current text, JSON or CSV output.
- [x] Add regression tests comparing application results with existing CLI
  report outputs.

### 4.3 — Specify writing without implementing it yet

- [x] Define the `LedgerWriter` boundary and the supported write operations.
- [x] Decide transaction identity, validation-before-write, atomicity,
  canonical formatting, include handling and conflict behaviour.
- [x] Keep writing unavailable until a storage backend can provide these
  guarantees explicitly.

*Placement: `pactole-app` owns use cases and contracts. `pactole-core` remains
pure; storage crates implement backend ports; CLI and web are independent
adapters.*

---

## Phase 5 — Web reports MVP (P1, v0.5)

*Goal: provide a local, extensible, read-only web interface over the shared
application layer.*

### 5.1 — Define the API contract

- [x] List what the web interface adds over the CLI: dashboard, period
  selection, charts and comparisons.
- [x] Define a versioned JSON API (`/api/v1`) for capabilities, balance,
  income, expenses, register and diagnostics.
- [x] Define consistent JSON error responses and map diagnostic codes without
  duplicating accounting rules.
- [x] Ensure the API does not expose storage-specific details to the UI.

### 5.2 — Build the server adapter

- [x] Create `pactole-web`, depending on `pactole-app` and `pactole-config`,
  but never on `pactole-cli`.
- [x] Add a `pactole serve` command as a thin CLI entry point, while keeping
  the HTTP server reusable independently of the CLI.
- [x] Bind to `127.0.0.1` by default, with explicit bind and port options.
- [x] Keep the MVP read-only; expose backend capabilities to the client.
- [x] Reload the project per request initially; add caching or file watching
  only after measuring the need.
- [x] Serve the bundled frontend shell and static assets from the same local
  server, while keeping API routes JSON-only.

### 5.3 — Build the extensible interface

- [x] Replace the bundled shell with the full Vuetify interface without
  requiring Node.js at runtime.
- [x] Implement a dashboard with current balances and month-to-date income and
  expenses.
- [x] Implement balance sheet, income statement and spending breakdown views.
- [x] Support period, grouping, commodity and valuation-date parameters already
  supported by the reporting API.
- [x] Make the UI consume `/api/v1/capabilities`, so read-only and read/write
  backends can use the same interface.
- [x] Add balance-history and period-comparison charts, with an exact-value
  table fallback.
- [x] Add the register and diagnostics views.
- [x] Provide English and French locales, light and dark themes, and keep
  filters in the URL.
- [x] Embed the built frontend in `pactole-web` and verify the committed bundle
  in CI.

#### 5.3.1 — Follow-ups from the interface review

None of these block the interface; they were recorded while reviewing the
delivered implementation.

- [x] Dashboard: reuse the shared `sectionAmounts` helper instead of defining
  a local copy, and stop matching the income sections by the English titles
  `"Income"`/`"Expenses"`: a custom `[reports]` classification renames them, so
  the month cards could silently read the wrong section.
- [x] Balance history: replace the twelve per-month `balance` requests (each
  one reloading the whole project) with a dedicated series endpoint or a batch
  route.
- [x] `useFilters`: react to route-query changes, so browser back/forward
  updates the visible filters instead of only the URL.
- [x] Register: turn the account filter into an autocomplete fed by the balance
  accounts, so a typo cannot silently produce an empty register.
- [x] Diagnostics: make the source location actionable (copy it, or open it in
  the editor) instead of displaying plain text.
- [x] Income and expenses: validate the date fields before sending, so an
  invalid date is a field error rather than a raw API error.
- [x] `formatMonth`: keep the year in tooltips but use a month-only label on
  the twelve-month axes, where the year is repeated on every tick.
- [x] `ChartCard` and `DiagnosticsTable`: use stable keys (category, series
  name, diagnostic code) instead of array indices in the table rows.
- [x] Embed the files at the root of `web/dist` (favicon, `robots.txt`, ...) in
  addition to `dist/assets`, so adding one does not require a server change.
- [x] Send `Cache-Control: no-store` on `/api/v1` responses: the ledger is
  reloaded per request, so a cached report would be stale.
- [x] Fix the `Host` allow-list for IPv6 loopback: `IpAddr`'s display form
  (`::1`) does not match the bracketed `Host` value (`[::1]:3000`).
- [x] Consider caching one `LedgerSnapshot` per request (or for a short TTL),
  now that a dashboard load issues several requests.
- [x] Re-read `how-to/use-the-web-interface.md` against the final UI (theme
  persistence and register chart wording) once these follow-ups land.

### 5.4 — Verify the boundary

- [x] Add HTTP integration tests using `fixtures/journal`.
- [x] Check that web JSON results agree with the corresponding CLI JSON
  reports.
- [x] Test malformed journals, missing includes, partial analysis and
  multi-commodity reports through the API.

---

## Phase 6 — Envelope budgeting (P2, v0.7)

*Goal: answer "am I on budget?" from the ledger, without a second accounting
model.*

### 6.1 — Decide the model

- [ ] Write a short design note comparing the two models, and pick one.
- [ ] Define the period semantics (monthly, annual, and what happens to an
  unused amount).
- [ ] Define the interaction with a partially-elapsed month.

### 6.2 — Declare budgets

- [ ] Add the budget declaration (a `budget` directive, or `custom "budget"`).
- [ ] Support an amount, a commodity, a period and a target account.
- [ ] Validate the target account, the commodity, and the period.
- [ ] Add LSP support.

### 6.3 — Report budgets

- [ ] `pactole budget [--month YYYY-MM]`: planned, actual, remaining, and the
  deviation.
- [ ] Show the actual spending of the budgeted account, restricted to the
  relevant postings.
- [ ] Report the budget as a warning (or an error, when configured) when it is
  exceeded.
- [ ] Reuse the Phase 1 reporting API; do not write a second accounting path.
- [ ] Expose budget queries through `pactole-app` so the CLI and web reuse the
  same result model.

### 6.4 — Envelopes, if the design note asks for them

- [ ] Define how an envelope is represented, without polluting the account
  tree if possible.
- [ ] Define the transfers between envelopes, and the carried-over balance.
- [ ] Report the envelope balances over time.

---

## Phase 7 — Web advanced capabilities (P3)

*Goal: extend the web facade without coupling it to a particular storage
backend or adding accounting logic to the UI.*

### 7.1 — Extend the interface

- [ ] Add file watching or server-sent events after measuring the MVP reload
  behaviour.
- [x] Add charts over time and period comparison.
- [ ] Show each spending category against its average over the last twelve
  months on the dashboard. It needs a core calculation over calendar months:
  the comparison report requires two periods of the same length.
- [ ] Group the diagnostics view by file, with the error and warning counts of
  each file in its header.
- [ ] Add the budget view once Phase 6 exists.
- [x] Ship the front-end as embedded static assets, without requiring Node.js
  at runtime.

### 7.2 — Add writing and alternate backends

- [ ] Add write routes only after the `LedgerWriter` contract is implemented
  and the selected backend advertises the `write` capability.
- [ ] Add a database-backed storage crate implementing the same application
  contracts, without changing the web UI.
- [ ] Add optimistic concurrency or another explicit conflict strategy before
  enabling multi-client writes.

---

## Continuous work

These items improve the existing product without waiting for a phase:

- [x] Expose formatting through the LSP (`textDocument/formatting`), by
  calling the canonical formatter.
- [ ] Implement `textDocument/documentSymbol`.
- [ ] Build a positioned symbol index (accounts, payees, commodities, tags,
  links), shared by completion, hover, navigation and rename.
- [ ] Only suggest accounts that are usable on the current date, and never
  suggest a closed account after its closing date.
- [ ] Show the current balance of an account in hover.
- [ ] Add a quick fix inserting an inferred amount when a transaction has a
  single possible implicit posting.
- [ ] Add a configurable CSV import, reusing the `ImportRecord` pipeline and
  the rule engine, with a `--preview` mode and a documented deduplication key.
- [ ] Improve import idempotence and provenance: report imported, skipped and
  ambiguous transactions separately.
- [ ] Add an analysis cache, only after measuring the analysis time on real
  journals; keep it outside `pactole-storage-fs` if that preserves its
  current responsibility.
- [ ] Extend the editor integrations: a tested Helix configuration, Neovim
  documentation, and snippets for the common directives.
- [ ] Test the LSP against several clients, especially UTF-16 ones.
- [ ] Introduce incremental LSP synchronization only if full synchronization
  becomes a measured problem.
- [ ] Keep `pactole-core` free of I/O, `pactole-syntax` free of domain
  models, and `pactole-import` free of file-format knowledge.

---

## Explicitly out of scope

- Lot tracking and securities (`{cost}`, `{}`).
- A graph of "value" independent of a price.
- A hosted or multi-user service; the web interface stays local.
- Writing back to the ledger from the web interface before the application
  write contract and a storage backend provide explicit validation, atomicity
  and conflict guarantees (Phase 7).
- Beancount's `event`, `query` and `plugin` directives.
- A graphical desktop application.

---

## Recommended delivery order

1. **Phase 0** — refresh the documentation, type the diagnostic codes, support
   partial analyses, strengthen the tests.
2. **Phase 1** — the reporting API, then the balance sheet, the income
   statement, the spending breakdowns and the CLI output options.
3. **Phase 2** — the multi-currency model, then the `price` directive, the
   price annotations, the converted balancing, and the valued reports.
4. **Phase 3** — the grammar, selectively, in order of real usage.
5. **Phase 4** — the shared application layer and the file-backed service.
6. **Phase 5** — the local web reports MVP, as a facade over the application
   layer.
7. **Phase 6** — the budget declaration and budget report, exposed through the
   shared application layer.
8. **Phase 7** — advanced web features, writing and the database backend.

This order maximizes user value while reusing the foundations already in
place: tolerant analysis, spans, include resolution, the domain model, the
canonical formatter, the import pipeline, and the layered configuration.
