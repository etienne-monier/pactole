#![warn(missing_docs)]
#![warn(clippy::missing_docs_in_private_items)]

//! Pure domain models, validation and reporting for Pactole journals.
//!
//! This crate performs no I/O and has no dependency on the parser or storage
//! layers. A typical consumer builds a [`Journal`], validates it with
//! [`validate_journal`] or [`validate_journal_all`], then produces a register
//! report with [`register`] or a render-agnostic [`Report`]. Monetary values
//! use [`rust_decimal::Decimal`].

use jiff::civil::Date;

/// Parses a Pactole date in the strict `YYYY-MM-DD` form.
pub fn parse_date(value: &str) -> Result<Date, String> {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[..4]
            .iter()
            .chain(bytes[5..7].iter())
            .chain(bytes[8..].iter())
            .all(u8::is_ascii_digit)
    {
        return Err(format!("invalid date `{value}`; expected YYYY-MM-DD"));
    }

    let year = value[0..4]
        .parse::<i16>()
        .map_err(|error| error.to_string())?;
    let month = value[5..7]
        .parse::<i8>()
        .map_err(|error| error.to_string())?;
    let day = value[8..10]
        .parse::<i8>()
        .map_err(|error| error.to_string())?;
    Date::new(year, month, day).map_err(|error| error.to_string())
}

#[cfg(test)]
mod date_tests {
    use super::parse_date;

    #[test]
    fn parses_strict_iso_dates() {
        assert_eq!(parse_date("2026-01-05").unwrap().to_string(), "2026-01-05");
    }

    #[test]
    fn rejects_non_canonical_date_forms() {
        for value in ["2026-1-5", "2026-01-05T10:00", "26-01-05", ""] {
            assert!(
                parse_date(value).is_err(),
                "accepted invalid date `{value}`"
            );
        }
    }

    #[test]
    fn rejects_invalid_calendar_dates() {
        assert!(parse_date("2026-02-29").is_err());
    }
}

/// Declared accounts and their lifecycle.
mod accounts;
/// Stable diagnostic codes shared by frontends.
mod diagnostics;
/// Domain and validation error types.
mod errors;
/// Journal and accounting domain models.
mod models;
/// Register report computation.
mod register;
/// Render-agnostic financial reports.
mod report;
/// Storage traits independent of concrete backends.
mod traits;
/// Journal invariant validation.
mod validation;

pub use crate::accounts::{AccountDeclaration, declared_accounts};
pub use crate::diagnostics::DiagnosticCode;
pub use crate::errors::{ModelError, ValidationError};
pub use crate::models::{
    AccountName, Amount, Balance, Close, Commodity, CommodityName, Entry, Journal, Metadata,
    MetadataKey, Open, Payee, Posting, Price, Transaction, TransactionCost,
    TransactionCostAnnotation, TransactionStatus,
};
pub use crate::register::{RegisterEntry, RegisterFilter, register};
pub use crate::report::{
    AccountBalances, AccountClassification, AccountGrouping, Amounts, CashFlow, ComparisonLine,
    ComparisonReport, ComparisonValuation, DailyFlowDay, DiffDirection, DiffMode, ExpenseGrouping,
    ExpenseOptions, FlowAmounts, IncomeGrouping, MonthFlow, NetWorth, Period, ReferenceDate,
    Report, ReportError, ReportFormat, ReportLine, ReportScope, ReportSection, Valuation,
    ValuationPrice, Valuator, balance_sheet, compare_reports, daily_flow, expense_breakdown,
    expense_breakdown_with_options, income_statement, monthly_flow, net_worth, net_worth_change,
    periods_have_same_length, previous_period,
};
pub use crate::traits::ReadableStorage;
pub use crate::validation::{
    MissingData, ValidationIssue, ValidationReport, unused_declarations, unused_declarations_with,
    validate_journal, validate_journal_all, validate_journal_all_with,
};
