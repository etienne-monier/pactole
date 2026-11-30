---
title: Use the web interface
description: Browse balances, income, expenses, the register and diagnostics in a local web interface.
sidebar:
  order: 7
---

Pactole ships a local, read-only web interface. It is served by the same binary
as the CLI and does not require Node.js at runtime.

## Start the server

```sh
pactole serve ledger.pactole
```

The interface is available at <http://127.0.0.1:3000>. Use `--port` or `--bind`
to change the listening address:

```sh
pactole serve ledger.pactole --port 8080
```

The project is reloaded for every request, so saving a journal file and
refreshing the page is enough to see the change. The server does not expose
write operations.

## Views

The navigation drawer gives access to:

- **Dashboard** — a household overview in a single reference currency (the
  `[reports] currency` setting, a choice in the page header, or the only
  commodity of the ledger):
  - four key figures with a sparkline: net worth and its change over the
    month, income, expenses, and savings with the savings rate. A toggle
    switches between the current and the previous complete month;
  - a twelve-month cash-flow chart (income above the axis, expenses below,
    balance as a line); selecting a month opens the expenses of that month;
  - net worth over time, spending by category (accounts at level 2) and the
    top payees of the selected month;
  - the balance of each asset account with its twelve-month trend, and the
    latest movements on the asset accounts;
  - a collapsed daily spending calendar whose days link to a day detail.
- **Balance sheet** — assets, liabilities and equity at a reference date, with
  an optional valuation currency and date. Above the table, key figures show
  the net worth (with its change over the month), assets and liabilities, then
  net worth over the last twelve months and the largest asset and liability
  accounts at level 2. Equity only appears in the table.
- **Income statement** — income and expenses over a period, grouped by account,
  payee or tag. Above the table, key figures show income, expenses and
  savings (with the savings rate), then a monthly cash-flow chart and the
  largest income and expense lines. Selecting a month restricts the page to it.

  The key figures and charts of both pages are shown in one currency: the one
  of the **Currency** filter, else `[reports] currency`, else the only
  commodity of the ledger. With several commodities and none of these, the page
  asks for a currency. The table keeps following the filters.
- **Expenses** — spending breakdown grouped by account, payee, tag or month,
  with optional comparison against another period. When the table shows every
  account level, the charts group accounts at level 2 so no amount is drawn
  twice; monthly charts keep the calendar order.
- **Register** — filtered postings with their running balance, and a balance
  chart when the filter targets a single account. The account filter offers
  every declared account and its parent accounts.
- **Diagnostics** — syntax, lowering, include, analysis and business
  diagnostics, with their stable code and source location. A source location
  can be copied for use in an editor.

Filters are applied explicitly: edit the fields, then press **Apply**. The
applied filters are kept in the URL, so a view can be bookmarked or shared.
Browser back and forward navigation restores the filters and reloads the view.

## Small screens

On a narrow screen the interface adapts:

- the theme, language and privacy actions move into a **⋮** menu of the top
  bar;
- the filters are collapsed behind a **Filters** button, next to a chip for
  each applied filter; the cross of a chip removes that filter;
- chart axes show abbreviated amounts (`12 k`) and long labels are truncated,
  while tooltips and the table view keep the exact amounts;
- the register is a list of entries instead of a table, and the dashboard
  calendar covers the last four months instead of twelve.

## Privacy mode

The eye button of the top bar hides every amount: tables and key figures are
blurred, charts are blurred and their tooltips show `•••` instead of the
amounts. Reveal a blurred table amount by focusing it.

## Charts and exact amounts

Charts show one series per commodity and never add different commodities
together. The values displayed in tooltips and in the table view are the exact
decimal strings returned by the API; chart geometry is the only place where a
number is derived from them. Every chart has a table toggle.

## Language and theme

The interface is available in English and French. It starts with the browser
language when it is supported, then English, and remembers an explicit choice
in local storage. The light and dark themes follow the system preference until
you choose one. Charts, tooltips and the calendar follow the theme.

## API

The interface is a client of the versioned `/api/v1` JSON API. See the
[web API contract](/reference/web-api/) for the routes, query parameters and
error responses. The frontend bundle is embedded in the `pactole-web` crate, so
installing the CLI is enough to serve it.
