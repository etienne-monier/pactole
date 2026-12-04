# Pactole Roadmap

This document describes the work planned after Pactole 0.5.0. It is the
single source of truth for planned work; delivered work belongs in
`CHANGELOG.md` and the git history.

Priorities are indicative:

- **P0** — required for a reliable and usable product;
- **P1** — high-value consolidation and distribution work;
- **P2** — major product capabilities;
- **P3** — advanced, exploratory, or usage-driven work.

The roadmap is organized around four main directions. The order is deliberate:
consolidation comes first, then querying and budgeting, while writing is
introduced only after the security and application contracts are solid.

---

## Current state

Pactole 0.5.0 already provides:

- a pure domain core with exact decimal arithmetic and multi-currency reports;
- tolerant multi-file analysis, includes, partial-analysis diagnostics and a
  canonical formatter;
- CLI reports for balance, income, expenses and register;
- OFX import with FITID-based idempotence;
- an LSP with diagnostics, completion, hover, navigation, rename, code actions
  and formatting;
- a shared application layer and a local read-only web server;
- a bundled Vue/Vuetify dashboard with reports, charts, filters, English and
  French locales, and dark mode.

The foundations are intentionally kept separate: `pactole-core` remains free
of I/O, `pactole-syntax` remains purely syntactic, configuration stays in the
leaf `pactole-config` crate, and storage backends implement application ports.

---

## Direction A — Consolidation and distribution (P0/P1)

**Goal:** make Pactole easy to discover, install, understand and operate
safely before adding more advanced features.

### A1 — Consistent transaction-status semantics

- [ ] Audit the use of `Cleared`, `Pending` and `Uncleared` across the CLI,
  reports, web API, dashboard and register views.
- [ ] Define the semantics of status filters for stock reports, flow reports,
  comparisons and running balances.
- [ ] Expose one shared status-filter model through `pactole-core` and
  `pactole-app`, rather than implementing independent command-specific filters.
- [ ] Add the corresponding CLI options, API parameters and web controls where
  they are useful.
- [ ] Document the default behaviour and add regression tests for every report
  affected by the decision.

### A2 — User documentation and onboarding

- [ ] Reorganize the documentation around a clear first-use path: install,
  initialize a ledger, record a transaction, import a statement and read a
  report.
- [ ] Improve the `pactole init` experience and provide a ready-to-run example
  journal for new users.
- [ ] Add practical recipes for common workflows: account lifecycle,
  reconciliation, includes, multi-currency reports, OFX import and editor
  integration.
- [ ] Audit the README and all user documentation against the actual CLI, web
  interface and configuration schema.
- [ ] Keep CLI help, reference documentation and documentation synchronization
  tests aligned.

### A3 — Simple installation

- [ ] Publish release artifacts in a format supported by `cargo binstall`.
- [ ] Document installation with `cargo binstall` as the first distribution
  path.
- [ ] Provide checksums and a tested upgrade procedure.
- [ ] Consider native package managers only after the binary release process is
  stable.

### A4 — CI, releases and artifacts

- [ ] Build release binaries for the supported operating systems and
  architectures.
- [ ] Attach archives, checksums and metadata to GitHub releases.
- [ ] Test the installed release artifact, not only workspace builds.
- [ ] Make the release workflow validate version/tag consistency, packaging and
  the `cargo binstall` layout.
- [ ] Keep formatting, clippy, workspace tests, documentation and frontend
  bundle checks in CI.
- [ ] Publish the container image to GHCR once the container workflow exists.

### A5 — LAN web deployment, authentication and transport security

- [ ] Add a multi-stage `Dockerfile` using a minimal runtime image and a
  non-root user.
- [ ] Provide a Docker Compose example with the ledger mounted read-only.
- [ ] Add CI that builds the image and performs a smoke test against
  `/api/v1/capabilities`.
- [ ] Support LAN binding explicitly, while keeping loopback as the default.
- [ ] Add single-user authentication based on one shared secret, supplied via
  an environment variable or a Docker secret. Never store it in
  `pactole.toml` or log it.
- [ ] Use a secure password/secret verification mechanism; do not compare or
  persist a plaintext secret in the application.
- [ ] Protect browser sessions with `HttpOnly`, appropriate `SameSite` and
  `Secure` cookies when TLS is enabled; return structured JSON `401` responses
  for API clients.
- [ ] Refuse unsafe non-loopback operation without authentication, except for
  an explicit and clearly named insecure development option.
- [ ] Rate-limit failed authentication attempts and retain host-header
  validation.
- [ ] Recommend a reverse proxy such as Caddy for TLS termination, with a
  documented LAN setup and internal certificate option. Native TLS is not a
  prerequisite for the first deployment path.
- [ ] Document that the server is single-user, not a hosted multi-user service,
  and that data-at-rest protection belongs to disk, backup or `age`/`sops`
  encryption rather than the ledger format itself.

### A6 — Developer and maintainer documentation

- [ ] Add `CONTRIBUTING.md` with the development, testing and review workflow.
- [ ] Document crate boundaries, the analysis pipeline, application ports and
  frontend architecture outside the agent-specific instructions.
- [ ] Document grammar regeneration, fixture maintenance, documentation sync
  tests and frontend asset generation.
- [ ] Document the release procedure, version policy, MSRV and dependency
  update policy.

---

## Direction B — Query language and modular dashboard (P2)

**Goal:** make arbitrary analysis possible without adding accounting logic to
the frontend, and let users compose dashboards from reusable results.

### B1 — Beancount-inspired query language

This is a query language inspired by Beancount's query workflow, not an
attempt to reproduce Beancount's complete language or plugin system.

- [ ] Write a design note covering `SELECT`, `FROM`, `WHERE`, `GROUP BY`,
  `ORDER BY`, limits, dates, status, payees, accounts, tags, links, metadata
  and amounts.
- [ ] Specify multi-commodity behaviour: no implicit cross-commodity sums and
  explicit valuation when conversion is requested.
- [ ] Decide whether queries are inline only, stored in files, or both.
- [ ] Create a pure `pactole-query` crate with lexer/parser, validated query
  representation and execution over a journal or application snapshot.
- [ ] Expose `pactole query` with text, JSON and CSV output.
- [ ] Expose a versioned `/api/v1/query` endpoint with the same result model.
- [ ] Add query diagnostics and tests for invalid syntax, invalid fields,
  multi-currency results and status filters.
- [ ] Add editor support only after the language and file format stabilize.

### B2 — Modular web dashboard

- [ ] Define a widget model for key figures, charts, tables and query results.
- [ ] Make the dashboard layout configurable without duplicating accounting
  calculations in Vue.
- [ ] Decide whether dashboard definitions belong in `pactole.toml` or in a
  dedicated dashboard file.
- [ ] Allow users to add, remove and reorder widgets while keeping the current
  dashboard as the default layout.
- [ ] Add query-backed widgets after B1 is stable.
- [ ] Complete the existing follow-ups where useful: category averages over
  twelve months, diagnostics grouped by file, and measured live reload/SSE.

---

## Direction C — Envelope budgeting (P2)

**Goal:** answer “am I on budget?” while preserving the journal as the source
of truth.

The first implementation should be a budget layer over the existing ledger,
not a second accounting model. True envelopes are a later extension if real
usage proves that planned-vs-actual budgets are insufficient.

### C1 — Budget model

- [ ] Define monthly and annual period semantics, partial periods, unused
  amounts and carry-over behaviour.
- [ ] Define whether budgets target exact accounts, account prefixes, tags or a
  combination of these.
- [ ] Decide on a dedicated `budget` directive versus structured `custom`
  metadata, including the impact on formatting, LSP and imports.
- [ ] Specify commodity and valuation rules for budgets.

### C2 — Budget declarations and validation

- [ ] Add budget declarations with amount, commodity, period and target.
- [ ] Validate targets, dates, commodities and duplicate declarations.
- [ ] Add LSP completion, diagnostics and declaration navigation.

### C3 — Budget reports and interfaces

- [ ] Add `pactole budget` with planned, actual, remaining and variance values.
- [ ] Expose budget queries and result types through `pactole-app`.
- [ ] Add the web budget view and dashboard widgets.
- [ ] Define whether an exceeded budget is informational, a warning or a
  configurable validation error.
- [ ] Reuse the existing reporting and valuation APIs; do not create a second
  transaction aggregation path.

### C4 — True envelopes, if needed

- [ ] Define envelope balances, transfers and carry-over without polluting the
  account tree if possible.
- [ ] Implement this only after the first budget model has been used and its
  limitations are understood.

---

## Direction D — Writable backends (P3)

**Goal:** allow safe transaction entry and future editing without weakening
validation, atomicity or the read-only backend contract.

### D1 — File-backed writer

- [ ] Implement the already-defined `LedgerWriter` contract for the filesystem
  backend.
- [ ] Define stable entry identity, revision calculation and optimistic
  conflict detection.
- [ ] Validate before writing, format canonically and commit atomically.
- [ ] Define include-target rules and safe behaviour for read-only or generated
  files.
- [ ] Add transaction creation through the CLI and application layer before
  adding editing or deletion.

### D2 — Authenticated web and CLI writes

- [ ] Add write capabilities only when the selected backend explicitly supports
  them.
- [ ] Add web API write routes and a transaction-entry form after A5
  authentication is available.
- [ ] Add conflict and validation errors that are actionable in the UI.
- [ ] Keep the same frontend usable with read-only backends.

### D3 — Alternate storage backend

- [ ] Decide whether a database-backed storage crate is justified by real use
  cases.
- [ ] If justified, implement it behind the same `LedgerReader`/`LedgerWriter`
  and application contracts.
- [ ] Add explicit transaction identity, migrations, backups and concurrency
  guarantees before exposing it as a supported backend.

---

## Direction E — Grammar and import work driven by usage (P3)

These are deliberately no longer a top-level delivery phase. They should be
implemented when a concrete workflow justifies them, as complete vertical
features: grammar, parser generation, lowering, formatting, LSP support, tests
and documentation.

- [ ] String escape sequences.
- [ ] `pad`.
- [ ] `note` and `document`.
- [ ] `option` and `custom`, if they remain useful after the budget design.
- [ ] CSV import using the existing `ImportRecord` and rule pipeline.
- [ ] Improve import provenance and reporting of imported, skipped and
  ambiguous transactions.
- [ ] Add explicit diagnostics for unsupported Beancount concepts where useful.

`event`, Beancount `query` files and `plugin` execution remain outside the
ledger grammar. The Pactole query language in Direction B is a separate,
controlled feature.

---

## Continuous quality work

- [ ] Keep `cargo fmt --check`, clippy, workspace tests and documentation tests
  green.
- [ ] Keep property tests for balancing, formatting and UTF-16 LSP conversion.
- [ ] Add `textDocument/documentSymbol` and complete the shared symbol index
  when editor usage requires it.
- [ ] Suggest only accounts usable on the current date and show balances in
  hover where practical.
- [ ] Test the LSP against multiple clients, especially UTF-16 clients.
- [ ] Add analysis caching only after measuring real journals; keep it outside
  `pactole-storage-fs` if possible.
- [ ] Keep editor integrations, snippets and Neovim/Helix documentation
  current.
- [ ] Preserve the architecture boundaries between core, syntax, storage,
  import, application and presentation crates.

---

## Explicitly out of scope

- Lot tracking and securities (`{cost}`, `{}`) unless a future design changes
  this decision.
- A value graph independent of explicit prices.
- Hosted multi-user service, user accounts and role management. The planned web
  server is a local or LAN, single-user service protected by one shared secret.
- Encryption of the plaintext ledger format. Protect data at rest through the
  operating system, encrypted storage or encrypted backups.
- Writing before validation, atomicity, conflict detection and authentication
  are implemented together.
- A graphical desktop application.

---

## Recommended delivery order

1. **A1–A2:** status semantics, onboarding and user documentation.
2. **A3–A4:** `cargo binstall`, release artifacts and CI.
3. **A5–A6:** authenticated LAN deployment, Docker, TLS/reverse-proxy
   guidance, and maintainer documentation.
4. **B1:** query language and its CLI/application/API contracts.
5. **C:** budget-over-ledger model, reports and web view.
6. **B2:** modular dashboard and query-backed widgets.
7. **D1–D2:** safe file-backed writes, then authenticated web writes.
8. **D3 and E:** alternate storage and grammar/import improvements driven by
   demonstrated demand.

The key dependencies are intentional: query results and budgets reuse the
application/reporting layer; the dashboard consumes those stable contracts;
and writable web features wait for both the writer guarantees and the
single-user authentication boundary.
