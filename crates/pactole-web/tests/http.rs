use std::path::{Path, PathBuf};

use axum::{Router, body::to_bytes, http::StatusCode};
use pactole_app::Application;
use pactole_storage_fs::FsLedgerReader;
use pactole_web::{ServerOptions, router};
use serde_json::Value;
use tower::util::ServiceExt;

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(path)
}

fn fixture_router(path: &str) -> Router {
    let reader = FsLedgerReader::new(fixture(path), pactole_config::ValidationOptions::default());
    router(Application::new(reader), ServerOptions::default())
}

/// Router over the valid example journal with its own `pactole.toml`.
fn configured_journal_router() -> Router {
    let config = pactole_config::Config::load(
        Some(&fixture("journal/pactole.toml")),
        None,
        &pactole_config::Overrides::default(),
    )
    .unwrap();
    let reader = FsLedgerReader::new(
        fixture("journal/ledger.pactole"),
        pactole_config::ValidationOptions::default(),
    );
    let options = ServerOptions {
        reports: config.reports,
        ..ServerOptions::default()
    };
    router(Application::new(reader), options)
}

fn amount_of<'a>(amounts: &'a Value, commodity: &str) -> Option<&'a str> {
    amounts
        .as_array()?
        .iter()
        .find(|amount| amount["commodity"] == commodity)
        .and_then(|amount| amount["number"].as_str())
}

async fn get_json(router: Router, uri: &str) -> (StatusCode, Value) {
    let response = router
        .oneshot(
            axum::http::Request::get(uri)
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value = serde_json::from_slice(&body).unwrap_or_else(|error| {
        panic!(
            "response was not JSON ({error}): {}",
            String::from_utf8_lossy(&body)
        )
    });
    (status, value)
}

#[tokio::test]
async fn exposes_all_report_endpoints_for_the_fixture_project() {
    let endpoints = [
        "/api/v1/capabilities",
        "/api/v1/accounts",
        "/api/v1/balance?as_of=2026-03-31",
        "/api/v1/balance-series?dates=2026-01-31,2026-02-28,2026-03-31",
        "/api/v1/income?from=2026-01-01&to=2026-03-31",
        "/api/v1/daily-flow?from=2026-01-01&to=2026-03-31",
        "/api/v1/expenses?from=2026-01-01&to=2026-03-31",
        "/api/v1/register?account=Assets:Checking",
        "/api/v1/diagnostics",
    ];

    for endpoint in endpoints {
        let (status, body) = get_json(fixture_router("journal/ledger.pactole"), endpoint).await;
        assert_eq!(status, StatusCode::OK, "{endpoint}: {body}");
        assert!(body.is_object(), "{endpoint}: {body}");
    }
}

#[tokio::test]
async fn clean_fixture_has_no_diagnostics_and_keeps_multi_commodity_amounts() {
    let (status, diagnostics) = get_json(
        fixture_router("journal/ledger.pactole"),
        "/api/v1/diagnostics",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(diagnostics["data"]["diagnostics"], serde_json::json!([]));

    let (status, balance) = get_json(
        fixture_router("journal/ledger.pactole"),
        "/api/v1/balance?as_of=2026-03-31",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let amounts: Vec<&Value> = balance["data"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|section| section["lines"].as_array().into_iter().flatten())
        .flat_map(|line| line["amounts"].as_array().into_iter().flatten())
        .collect();
    assert!(
        !amounts.is_empty(),
        "the fixture should produce report amounts"
    );
    assert!(amounts.iter().all(|amount| amount["commodity"].is_string()));
}

#[tokio::test]
async fn accounts_list_every_declared_account_with_its_lifecycle() {
    let (status, body) =
        get_json(fixture_router("journal/ledger.pactole"), "/api/v1/accounts").await;

    assert_eq!(status, StatusCode::OK, "{body}");
    let accounts = body["data"]["accounts"].as_array().unwrap();
    let find = |name: &str| {
        accounts
            .iter()
            .find(|account| account["name"] == name)
            .unwrap_or_else(|| panic!("{name} is missing from {body}"))
    };
    assert_eq!(find("Depenses:Alimentation")["closed"], Value::Null);
    assert_eq!(find("Capitaux:Ouverture")["opened"], "2026-01-01");
    assert_eq!(find("Capitaux:Ouverture")["closed"], "2026-01-02");
    let names: Vec<&str> = accounts
        .iter()
        .map(|account| account["name"].as_str().unwrap())
        .collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
}

#[tokio::test]
async fn accounts_reject_unknown_parameters() {
    let (status, body) = get_json(
        fixture_router("journal/ledger.pactole"),
        "/api/v1/accounts?depth=2",
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "invalid-parameter");
}

#[tokio::test]
async fn daily_flow_keeps_exact_amounts_per_commodity() {
    let (status, body) = get_json(
        configured_journal_router(),
        "/api/v1/daily-flow?from=2026-01-01&to=2026-03-31",
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{body}");
    let commodities = body["data"]["commodities"].as_array().unwrap();
    assert!(!commodities.is_empty());
    let days = body["data"]["days"].as_array().unwrap();
    assert!(!days.is_empty());
    let mut previous = String::new();
    for day in days {
        let date = day["date"].as_str().unwrap().to_string();
        assert!(date > previous, "days must be sorted and unique");
        previous = date;
        for key in ["income", "expenses", "net"] {
            for amount in day[key].as_array().unwrap() {
                assert!(amount["number"].is_string(), "{amount}");
                assert!(commodities.contains(&amount["commodity"]), "{amount}");
            }
        }
    }
    assert!(body["data"]["valuation"].is_null());
}

#[tokio::test]
async fn settings_expose_the_reference_currency_and_account_roots() {
    let (status, body) = get_json(configured_journal_router(), "/api/v1/settings").await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["reporting_currency"], "EUR");
    assert_eq!(
        body["data"]["classification"]["assets"],
        serde_json::json!(["Actifs"])
    );
    // An omitted list keeps the default English root.
    assert_eq!(
        body["data"]["classification"]["liabilities"],
        serde_json::json!(["Liabilities"])
    );

    let (status, _) = get_json(configured_journal_router(), "/api/v1/settings?x=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn cash_flow_lists_every_month_and_adds_up_to_its_totals() {
    let (status, body) = get_json(
        configured_journal_router(),
        "/api/v1/cash-flow?from=2025-12-01&to=2026-03-31",
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{body}");
    let months = body["data"]["months"].as_array().unwrap();
    let labels: Vec<&str> = months
        .iter()
        .map(|month| month["month"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["2025-12", "2026-01", "2026-02", "2026-03"]);
    assert_eq!(months[0]["income"], serde_json::json!([]));
    assert_eq!(months[0]["start"], "2025-12-01");
    assert_eq!(months[3]["end"], "2026-03-31");

    let total_income: rust_decimal::Decimal = months
        .iter()
        .filter_map(|month| amount_of(&month["income"], "EUR"))
        .map(|number| number.parse::<rust_decimal::Decimal>().unwrap())
        .sum();
    let totals = &body["data"]["totals"];
    assert_eq!(
        amount_of(&totals["income"], "EUR").map(|number| number.parse().unwrap()),
        Some(total_income)
    );
    assert!(amount_of(&totals["savings_rate"], "EUR").is_some());
    assert!(body["data"]["valuation"].is_null());
}

#[tokio::test]
async fn net_worth_is_assets_minus_liabilities_with_its_change() {
    let (status, body) = get_json(
        configured_journal_router(),
        "/api/v1/net-worth?dates=2026-01-31,2026-02-28,2026-03-31",
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{body}");
    let points = body["data"]["points"].as_array().unwrap();
    assert_eq!(points.len(), 3);
    assert!(points[0]["change"].is_null());
    let parse = |value: Option<&str>| {
        value
            .map(|number| number.parse::<rust_decimal::Decimal>().unwrap())
            .unwrap_or_default()
    };
    for point in points {
        assert_eq!(
            parse(amount_of(&point["net_worth"], "EUR")),
            parse(amount_of(&point["assets"], "EUR"))
                - parse(amount_of(&point["liabilities"], "EUR"))
        );
    }
    assert_eq!(
        parse(amount_of(&points[2]["change"], "EUR")),
        parse(amount_of(&points[2]["net_worth"], "EUR"))
            - parse(amount_of(&points[1]["net_worth"], "EUR"))
    );
}

#[tokio::test]
async fn net_worth_values_each_point_at_its_own_date() {
    let (status, body) = get_json(
        configured_journal_router(),
        "/api/v1/net-worth?dates=2026-02-28,2026-03-31&convert_to=EUR",
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{body}");
    let points = body["data"]["points"].as_array().unwrap();
    assert_eq!(points[0]["valuation"]["date"], "2026-02-28");
    assert_eq!(points[1]["valuation"]["date"], "2026-03-31");
}

#[tokio::test]
async fn new_series_routes_reject_invalid_queries() {
    for uri in [
        "/api/v1/cash-flow?by=month",
        "/api/v1/net-worth",
        "/api/v1/net-worth?dates=2026-03-31,2026-01-31",
        "/api/v1/net-worth?dates=2026-03-31&at=2026-03-31",
    ] {
        let (status, body) = get_json(configured_journal_router(), uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {body}");
        assert_eq!(body["error"]["code"], "invalid-parameter", "{uri}");
    }
}

#[tokio::test]
async fn daily_flow_rejects_unknown_parameters() {
    let (status, body) = get_json(
        fixture_router("journal/ledger.pactole"),
        "/api/v1/daily-flow?from=2026-01-01&by=account",
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "invalid-parameter");
}

#[tokio::test]
async fn valued_fixture_reports_expose_conversion_provenance() {
    let (status, body) = get_json(
        fixture_router("journal/ledger.pactole"),
        "/api/v1/balance?as_of=2026-03-31&convert_to=EUR&at=2026-03-31",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["valuation"]["currency"], "EUR");
    assert_eq!(body["data"]["valuation"]["date"], "2026-03-31");
    assert!(body["data"]["valuation"]["prices"].is_array());
    assert!(body["data"]["valuation"]["missing"].is_array());
}

#[tokio::test]
async fn partial_fixture_reports_include_diagnostics() {
    let (status, body) = get_json(
        fixture_router("journal-partial/ledger.pactole"),
        "/api/v1/diagnostics",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let diagnostics = body["data"]["diagnostics"]
        .as_array()
        .expect("diagnostics must be an array");
    assert!(!diagnostics.is_empty());
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic["code"] == "analysis-incomplete"
            || diagnostic["code"] == "syntax-error"
            || diagnostic["code"] == "include-not-found"
    }));
}

#[tokio::test]
async fn invalid_report_query_returns_structured_json_error() {
    let (status, body) = get_json(
        fixture_router("journal/ledger.pactole"),
        "/api/v1/balance?as_of=not-a-date",
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "invalid-parameter");
    assert!(body["error"]["message"].is_string());
    assert!(body["error"].get("details").is_some());
}

#[tokio::test]
async fn missing_include_is_reported_through_the_api() {
    let root = std::env::temp_dir().join(format!(
        "pactole-web-missing-include-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let ledger = root.join("ledger.pactole");
    std::fs::write(&ledger, "include \"missing.pactole\"\n").unwrap();

    let reader = FsLedgerReader::new(ledger, pactole_config::ValidationOptions::default());
    let (status, body) = get_json(
        router(Application::new(reader), ServerOptions::default()),
        "/api/v1/diagnostics",
    )
    .await;

    std::fs::remove_dir_all(&root).ok();
    assert_eq!(status, StatusCode::OK);
    assert!(
        body["data"]["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| diagnostic["code"] == "include-not-found")
    );
}
