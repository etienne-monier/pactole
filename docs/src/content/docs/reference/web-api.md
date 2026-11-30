---
title: Web API contract
description: Versioned JSON contract for the local read-only web interface.
sidebar:
  order: 6
---

This document defines the HTTP contract for the local web interface introduced
in roadmap phase 5. The web server is a presentation adapter over `pactole-app`;
it must not implement accounting rules or expose the details of a particular
storage backend. See [Use the web interface](/how-to/use-the-web-interface/) for
the user-facing views.

The contract is read-only in the MVP. Write capabilities may be advertised by
a future backend, but no write route is part of version 1 of this API.

## Versioning and transport

All endpoints are rooted at `/api/v1` and return JSON:

```text
Content-Type: application/json
```

The API uses additive evolution within a version. Removing a field, changing
its type, or changing the meaning of an existing value requires a new API
version. Clients must use the stable `code` fields rather than matching human-
readable messages.

The server is local by default. Authentication and remote multi-user access are
outside the MVP contract. When it listens on a loopback address, requests whose
`Host` header is not the bind address or `localhost` are rejected with
`host-not-allowed`; binding to a non-loopback address is possible but prints a
warning because the ledger is then exposed without authentication.

## API surface

| Endpoint | Application use case | Purpose |
|---|---|---|
| `GET /api/v1/capabilities` | backend capabilities | Discover supported operations |
| `GET /api/v1/settings` | resolved `[reports]` configuration | Reference currency and account roots |
| `GET /api/v1/accounts` | `Application::accounts` | Accounts opened in the journal |
| `GET /api/v1/balance` | `BalanceQuery` | Balance sheet at a reference date |
| `GET /api/v1/net-worth` | `NetWorthQuery` | Assets, liabilities and net worth at several dates |
| `GET /api/v1/income` | `IncomeQuery` | Income and expenses over a period |
| `GET /api/v1/cash-flow` | `CashFlowQuery` | Income, expenses and balance per month |
| `GET /api/v1/daily-flow` | `DailyFlowQuery` | Daily income, expenses and net result |
| `GET /api/v1/expenses` | `ExpensesQuery` | Spending breakdown and comparisons |
| `GET /api/v1/register` | `RegisterQuery` | Filtered postings with running balances |
| `GET /api/v1/diagnostics` | `DiagnosticsQuery` | Current project diagnostics |

The dashboard is a UI composition of these endpoints. Every sum, difference,
change and savings rate it displays is computed by the server in exact decimals;
the interface only converts values to numbers to draw charts.

### `GET /api/v1/settings`

Returns the report settings resolved from `pactole.toml`. It takes no
parameter.

```json
{
  "data": {
    "reporting_currency": "EUR",
    "classification": {
      "assets": ["Actifs"],
      "liabilities": ["Liabilities"],
      "equity": ["Capitaux"],
      "income": ["Revenus"],
      "expenses": ["Depenses", "Impots"]
    }
  }
}
```

`reporting_currency` is `null` when `[reports] currency` is not configured. A
root list that is not configured keeps its default English root.

### `GET /api/v1/cash-flow`

Builds the income, expenses and balance of every calendar month of a period,
including months without activity. The first and last months are bounded by
the period. Only postings classified as income or expenses count.

| Parameter | Type | Meaning |
|---|---|---|
| `from` | date | Inclusive period start; defaults to January 1 of `to`'s year |
| `to` | date | Inclusive period end; defaults to today |
| `convert_to` | commodity | Optional valuation commodity |
| `at` | date | Valuation date for every month; defaults to `to` |
| `include_warnings` | boolean | Include warnings; defaults to `false` |

`data.months` holds, for each month, its `month` (`YYYY-MM`), `start`, `end`,
and the `income`, `expenses`, `net` and `savings_rate` amount arrays.
`data.totals` has the same four arrays for the whole period. Income and
expenses are positive. `savings_rate` is `net / income × 100` per commodity,
rounded to one decimal place, and is omitted for a commodity without positive
income. `data.valuation` describes the conversion when `convert_to` is used.

### `GET /api/v1/net-worth`

Builds assets, liabilities and net worth (assets minus liabilities) at each of
the requested dates.

| Parameter | Type | Meaning |
|---|---|---|
| `dates` | comma-separated dates | Required, sorted and unique, at most 366 |
| `convert_to` | commodity | Optional valuation commodity |
| `at` | date | Valuation date for every point; each point uses its own date by default. Requires `convert_to` |
| `include_warnings` | boolean | Include warnings; defaults to `false` |

`data.points` holds, for each date, the `assets`, `liabilities` (positive) and
`net_worth` amount arrays, the `change` of the net worth since the previous
point (`null` for the first one) and the point's `valuation`. With a
valuation, the change is computed from the valued amounts. The net worth does
not depend on the equity section, so it stays correct when some account roots
are unclassified.

### `GET /api/v1/daily-flow`

Builds daily income and expense activity for an inclusive period. Only
postings classified as `Income` or `Expenses` are included, so transfers
between balance-sheet accounts do not appear as income or expenses.

| Parameter | Type | Meaning |
|---|---|---|
| `from` | date | Inclusive period start; defaults to January 1 of `to`'s year |
| `to` | date | Inclusive period end; defaults to today |
| `convert_to` | commodity | Optional valuation commodity |
| `at` | date | Valuation date; defaults to `to` when conversion is requested |
| `include_warnings` | boolean | Include warnings; defaults to `false` |

```text
/api/v1/daily-flow?from=2026-01-01&to=2026-12-31&convert_to=EUR
```

The response contains `data.commodities` and `data.days`, with `date`, `income`,
`expenses` and `net` arrays. Only days with at least one transaction are
listed, in chronological order. Every amount is an exact decimal string and
amounts in different commodities are never combined. When `convert_to` is used, `data.valuation`
describes the prices used and any conversions that were unavailable.

## Common response rules

Report responses use this envelope:

```json
{
  "data": {},
  "diagnostics": []
}
```

`data` contains the result of the requested use case. `diagnostics` contains
warnings and non-blocking diagnostics produced while loading or calculating the
result. Blocking diagnostics are returned as a `ledger-unavailable` error.

Exact decimal amounts are always JSON strings. They must never be serialized
as JSON floating-point numbers:

```json
{
  "commodity": "EUR",
  "number": "1234.50"
}
```

An amount collection is therefore a set of per-commodity values. The API does
not implicitly add amounts in different commodities.

Dates use ISO `YYYY-MM-DD` strings. Absent optional values are represented by
`null`, not by an empty string.

Query parameters are validated strictly: an unknown parameter or a value of the
wrong type is rejected with `invalid-parameter` instead of being ignored.

## Capabilities

### `GET /api/v1/capabilities`

The response describes the backend rather than the current journal:

```json
{
  "capabilities": {
    "read": true,
    "write": false,
    "transactions": false,
    "budgets": false
  }
}
```

The web UI must use this endpoint instead of assuming that every backend is
writable or supports budgets. The local filesystem backend is read-only for the
MVP.

## Report endpoints

### `GET /api/v1/accounts`

Lists every account opened in the journal, sorted by name, with the date of
its `open` directive and, for a closed account, the date of its `close`
directive. Income and expense accounts, accounts with a zero balance and
closed accounts are all included.

| Parameter | Type | Meaning |
|---|---|---|
| `include_warnings` | boolean | Include warnings; defaults to `false` |

```json
{
  "data": {
    "accounts": [
      { "name": "Assets:Checking", "opened": "2026-01-01", "closed": null }
    ]
  },
  "diagnostics": []
}
```

### `GET /api/v1/balance`

Builds a balance sheet from `BalanceQuery`.

| Parameter | Type | Meaning |
|---|---|---|
| `as_of` | date | Inclusive reference date; defaults to today |
| `depth` | positive integer | Account depth to display |
| `convert_to` | commodity | Optional report valuation commodity |
| `at` | date | Valuation date; defaults to `as_of` when conversion is requested |
| `include_warnings` | boolean | Include warnings in `diagnostics`; defaults to `false` |

Example:

```text
/api/v1/balance?as_of=2026-10-30&depth=2&convert_to=EUR
```

The `data` value contains the report title, scope, sections, subtotals, totals,
the label of the total line and optional valuation provenance:

```json
{
  "data": {
    "title": "Balance sheet",
    "scope": { "kind": "as_of", "date": "2026-10-30" },
    "sections": [
      {
        "title": "Assets",
        "lines": [
          {
            "label": "Assets:Checking",
            "depth": 2,
            "amounts": [{ "commodity": "EUR", "number": "1250.00" }]
          }
        ],
        "subtotal": [{ "commodity": "EUR", "number": "1250.00" }]
      }
    ],
    "totals": [{ "commodity": "EUR", "number": "1250.00" }],
    "total_label": "Total",
    "valuation": null
  },
  "diagnostics": []
}
```

`total_label` is the label the text renderer uses for `totals` (`Total` for a
balance sheet, `Net result` for an income statement). Clients display it as-is
instead of hard-coding a label.

`totals` is the algebraic sum of the exact ledger balances. For a balanced,
fully classified journal it is often zero, so a dashboard should use the
per-section `subtotal` values instead.

### `GET /api/v1/income`

Builds an income statement from `IncomeQuery`.

| Parameter | Type | Meaning |
|---|---|---|
| `from` | date | Inclusive period start; defaults to January 1 of `to`'s year |
| `to` | date | Inclusive period end; defaults to today |
| `by` | `account`, `payee`, `tag` | Grouping; defaults to `account` |
| `depth` | positive integer | Account depth when `by=account` |
| `convert_to` | commodity | Optional report valuation commodity |
| `at` | date | Valuation date; defaults to `to` when conversion is requested |
| `include_warnings` | boolean | Include warnings; defaults to `false` |

The scope is represented as:

```json
{
  "kind": "period",
  "start": "2026-10-01",
  "end": "2026-10-30"
}
```

Period reports (`income` and `expenses`) use this shape. The balance sheet uses
`{ "kind": "as_of", "date": "2026-10-30" }`.

### `GET /api/v1/expenses`

Builds a spending breakdown from `ExpensesQuery`.

| Parameter | Type | Meaning |
|---|---|---|
| `from`, `to` | date | Inclusive report period |
| `by` | `account`, `payee`, `tag`, `month` | Expense grouping; defaults to `account` |
| `depth` | positive integer | Account depth when `by=account` |
| `uncategorized` | boolean | Include uncategorized transactions |
| `inactive` | boolean | Include inactive expense accounts |
| `compare` | `previous`, `absolute` | Request a comparison period |
| `compare_from`, `compare_to` | date | Explicit comparison period |
| `diff` | `absolute`, `percentage` | Difference representation; defaults to `absolute` |
| `reverse_diff` | boolean | Compute previous minus current; defaults to `false` |
| `convert_to` | commodity | Optional report valuation commodity |
| `at` | date | Valuation date |
| `include_warnings` | boolean | Include warnings; defaults to `false` |

The application-layer constraints apply unchanged:

- monthly grouping cannot be compared;
- comparison cannot be combined with `uncategorized` or `inactive`;
- compared periods must have the same length;
- `depth` applies only to account grouping.

The response contains the current report and, when requested, a comparison:

```json
{
  "data": {
    "current": {},
    "comparison": null
  },
  "diagnostics": []
}
```

### `GET /api/v1/register`

Lists matching postings and their running balances.

| Parameter | Type | Meaning |
|---|---|---|
| `account` | string | Account or account prefix |
| `from`, `to` | date | Inclusive transaction date bounds |
| `payee` | string | Payee substring filter |
| `narration` | string | Narration substring filter |
| `tag` | string | Transaction tag |
| `link` | string | Transaction link |
| `reference` | string | Exact external transaction reference |
| `status` | `cleared`, `pending`, `uncleared` | Transaction status |
| `convert_to` | commodity | Optional market-price valuation |
| `at` | date | Valuation date |
| `include_warnings` | boolean | Include warnings; defaults to `false` |

An empty result is successful and returns an empty `entries` array. The result
also includes `valuation` when conversion was requested.

## Diagnostics

### `GET /api/v1/diagnostics`

Returns diagnostics from the analyzed project.

| Parameter | Type | Meaning |
|---|---|---|
| `include_warnings` | boolean | Include warnings; defaults to `false` |

Example:

```json
{
  "data": {
    "diagnostics": [
      {
        "severity": "error",
        "origin": "business",
        "code": "account-not-open",
        "message": "account Assets:Checking is not open",
        "source": "journal.pactole",
        "span": {
          "start": { "line": 12, "column": 4 },
          "end": { "line": 12, "column": 19 }
        }
      }
    ]
  },
  "diagnostics": []
}
```

Diagnostic codes are the stable values from `DiagnosticCode::as_str()`. The
allowed origins are `syntax`, `lowering`, `include`, `analysis` and `business`;
the allowed severities are `error` and `warning`.

Source identifiers are logical project-relative names. Absolute filesystem
paths, loader types, Tree-sitter nodes and other storage details are not part
of the web contract. Lines and columns in HTTP responses are one-based and
refer to the source file identified by `source`. The current application
boundary exposes byte columns within UTF-8 lines, so spans include
`column_encoding: "utf8-byte"`; a future backend may provide a richer source
mapping without changing diagnostic codes.

## Error responses

Every failed request uses the same top-level shape:

```json
{
  "error": {
    "code": "invalid-query",
    "message": "comparison is not supported when grouping expenses by month",
    "details": null
  }
}
```

Clients must branch on `error.code`; `message` is for display and diagnostics.

| HTTP status | Error code | Meaning |
|---:|---|---|
| `400` | `invalid-parameter` | A parameter has an invalid syntax or value |
| `400` | `invalid-query` | Parameters form an unsupported combination |
| `400` | `undeclared-valuation-commodity` | The requested valuation commodity is absent |
| `400` | `report-error` | The report could not be computed (invalid period, valuation overflow) |
| `403` | `host-not-allowed` | The request `Host` header does not match the loopback server |
| `404` | `not-found` | The route or requested resource does not exist |
| `405` | `method-not-allowed` | The HTTP method is not supported |
| `422` | `ledger-unavailable` | Error diagnostics prevent report construction |
| `500` | `backend-error` | The backend could not load its snapshot |
| `500` | `application-error` | An unexpected application failure occurred |
| `501` | `capability-unavailable` | The backend lacks a required capability |

`ledger-unavailable` includes the blocking diagnostics in `details`:

```json
{
  "error": {
    "code": "ledger-unavailable",
    "message": "the ledger is unavailable because its diagnostics contain errors",
    "details": {
      "diagnostics": []
    }
  }
}
```

## Contract verification

The web adapter must verify the following contract cases with the shared
`fixtures/journal` project:

- capabilities expose a read-only backend;
- balance, income, expenses and register results contain exact decimal strings;
- multi-commodity results keep amounts separate;
- valuation exposes its target, date, used prices and missing conversions;
- expense comparison preserves the application-layer validation rules;
- diagnostics expose stable codes, origins, severities and project-relative sources;
- missing includes and partial analysis return structured diagnostics;
- malformed queries return the common error envelope;
- web JSON has the same report semantics as the corresponding CLI JSON output.

These tests belong to the HTTP adapter in the later server phase. They are
listed here so that changes to the API contract remain deliberate and
backwards-compatible.
