use crate::Diagnostic;
use pactole_core::{
    AccountDeclaration, Amounts, CashFlow, ComparisonReport, DailyFlowDay, NetWorth, ReferenceDate,
    RegisterEntry, Report, Valuation,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of a balance-sheet query.
pub struct BalanceResult {
    /// Generated report.
    pub report: Report,
    /// Diagnostics produced while building the report.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of an income-statement query.
pub struct IncomeResult {
    /// Generated report.
    pub report: Report,
    /// Diagnostics produced while building the report.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of a monthly income and expense query.
pub struct CashFlowResult {
    /// Months of the period and their totals.
    pub cash_flow: CashFlow,
    /// Optional valuation applied to every amount.
    pub valuation: Option<Valuation>,
    /// Diagnostics produced while building the months.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// One point of a net-worth series.
pub struct NetWorthPoint {
    /// Reference date of the point.
    pub date: ReferenceDate,
    /// Assets, liabilities and net worth at that date.
    pub value: NetWorth,
    /// Net-worth change since the previous point, absent for the first one.
    pub change: Option<Amounts>,
    /// Optional valuation applied to the point.
    pub valuation: Option<Valuation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of a net-worth series query.
pub struct NetWorthResult {
    /// Points in the requested order.
    pub points: Vec<NetWorthPoint>,
    /// Diagnostics produced while loading the journal.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of a declared-accounts query.
pub struct AccountsResult {
    /// Accounts opened in the journal, sorted by name.
    pub accounts: Vec<AccountDeclaration>,
    /// Diagnostics produced while loading the journal.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of a daily income and expense activity query.
pub struct DailyFlowResult {
    /// Days with at least one transaction, in chronological order.
    pub days: Vec<DailyFlowDay>,
    /// Optional valuation applied to the daily amounts.
    pub valuation: Option<Valuation>,
    /// Diagnostics produced while building the activity.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of an expense-breakdown query.
pub struct ExpensesResult {
    /// Report for the requested period.
    pub current: Report,
    /// Optional comparison report.
    pub comparison: Option<ComparisonReport>,
    /// Diagnostics produced while building the reports.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq)]
/// Result of a register query.
pub struct RegisterResult {
    /// Matching register entries.
    pub entries: Vec<RegisterEntry>,
    /// Optional valuation applied to the register.
    pub valuation: Option<Valuation>,
    /// Diagnostics produced while building the register.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Result of a diagnostics query.
pub struct DiagnosticsResult {
    /// Diagnostics returned by the backend.
    pub diagnostics: Vec<Diagnostic>,
}

impl DiagnosticsResult {
    /// Returns whether at least one error is present.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }

    /// Returns whether at least one warning is present.
    pub fn has_warnings(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_warning)
    }
}
