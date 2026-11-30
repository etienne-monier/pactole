use pactole_core::{
    Amounts, ExpenseGrouping, FlowAmounts, RegisterEntry, Report, Valuator, balance_sheet,
    compare_reports, daily_flow, declared_accounts, expense_breakdown_with_options,
    income_statement, monthly_flow, net_worth, net_worth_change, periods_have_same_length,
    register,
};

use crate::backend::{LedgerReader, LedgerSnapshot};
use crate::capabilities::{BackendCapabilities, Capability};
use crate::diagnostics::Diagnostic;
use crate::errors::{ApplicationError, InvalidQuery, WriteError};
use crate::queries::{
    BalanceQuery, CashFlowQuery, DailyFlowQuery, DiagnosticsQuery, ExpensesQuery, IncomeQuery,
    NetWorthQuery, RegisterQuery, ValuationRequest,
};
use crate::results::{
    AccountsResult, BalanceResult, CashFlowResult, DailyFlowResult, DiagnosticsResult,
    ExpensesResult, IncomeResult, NetWorthPoint, NetWorthResult, RegisterResult,
};
use crate::writer::{LedgerWriter, WriteRequest, WriteResult, WriteTransactionRequest};

/// Application use cases backed by a ledger reader.
pub struct Application<R> {
    /// Backend used for read operations.
    reader: R,
}

/// Application use cases that can persist changes through a writer.
pub struct WritableApplication<R, W> {
    /// Backend used to load snapshots.
    reader: R,
    /// Backend used to persist writes.
    writer: W,
}

impl<R: LedgerReader, W: LedgerWriter> WritableApplication<R, W> {
    /// Creates a writable application service.
    pub fn new(reader: R, writer: W) -> Self {
        Self { reader, writer }
    }

    /// Returns the writer capabilities.
    pub fn capabilities(&self) -> BackendCapabilities {
        self.writer.capabilities()
    }

    /// Validates and writes one transaction through the backend writer.
    pub fn write_transaction(
        &mut self,
        request: WriteTransactionRequest,
    ) -> Result<WriteResult, ApplicationError> {
        if !self.writer.capabilities().supports(Capability::Write) {
            return Err(ApplicationError::CapabilityUnavailable {
                capability: Capability::Write,
            });
        }
        if !self
            .writer
            .capabilities()
            .supports(Capability::Transactions)
        {
            return Err(ApplicationError::CapabilityUnavailable {
                capability: Capability::Transactions,
            });
        }

        let snapshot = self.reader.snapshot()?;
        let (journal, diagnostics) = match snapshot {
            LedgerSnapshot::Ready {
                journal,
                revision: _,
                diagnostics,
            } => (journal, diagnostics),
            LedgerSnapshot::Unavailable { diagnostics } => {
                return Err(ApplicationError::LedgerUnavailable { diagnostics });
            }
        };
        if request.options.validation == crate::ValidationPolicy::RejectWarnings
            && diagnostics.iter().any(Diagnostic::is_warning)
        {
            return Err(ApplicationError::WarningsRejected { diagnostics });
        }

        let mut candidate = journal;
        candidate.entries.push(pactole_core::Entry::Transaction(
            request.transaction.clone(),
        ));
        let validation = pactole_core::validate_journal_all(candidate);
        if !validation.issues.is_empty() {
            return Err(ApplicationError::Write(WriteError::ValidationFailed {
                diagnostics: validation
                    .issues
                    .into_iter()
                    .map(|issue| Diagnostic {
                        source: None,
                        span: None,
                        severity: crate::DiagnosticSeverity::Error,
                        origin: crate::DiagnosticOrigin::Business,
                        code: issue.error.code(),
                        message: issue.error.to_string(),
                    })
                    .collect(),
            }));
        }

        self.writer
            .write(WriteRequest::Transaction(request))
            .map_err(ApplicationError::from)
    }
}

impl<R: LedgerReader> Application<R> {
    /// Creates an application service around `reader`.
    pub fn new(reader: R) -> Self {
        Self { reader }
    }

    /// Returns the capabilities advertised by the reader.
    pub fn capabilities(&self) -> BackendCapabilities {
        self.reader.capabilities()
    }

    /// Returns diagnostics produced by the backend.
    pub fn diagnostics(
        &self,
        query: DiagnosticsQuery,
    ) -> Result<DiagnosticsResult, ApplicationError> {
        self.require_read()?;
        let snapshot = self.reader.snapshot()?;
        let diagnostics = filter_diagnostics(snapshot.diagnostics(), query.include_warnings);
        Ok(DiagnosticsResult { diagnostics })
    }

    /// Builds a balance sheet.
    pub fn balance(&self, query: BalanceQuery) -> Result<BalanceResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        build_balance(&journal, diagnostics, query)
    }

    /// Builds several balance sheets from one validated journal snapshot.
    pub fn balance_series(
        &self,
        queries: &[BalanceQuery],
    ) -> Result<Vec<Result<BalanceResult, ApplicationError>>, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        queries
            .iter()
            .map(|query| build_balance(&journal, diagnostics.clone(), query.clone()).map(Ok))
            .collect()
    }

    /// Builds an income statement.
    pub fn income(&self, query: IncomeQuery) -> Result<IncomeResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        validate_valuation(&journal, query.valuation.as_ref())?;

        let mut report = income_statement(
            &journal,
            query.period,
            &query.classification,
            query.grouping,
        );
        value_report(&mut report, &journal, query.valuation.as_ref())?;

        Ok(IncomeResult {
            report,
            diagnostics,
        })
    }

    /// Lists the accounts opened in the journal.
    pub fn accounts(&self) -> Result<AccountsResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        Ok(AccountsResult {
            accounts: declared_accounts(&journal),
            diagnostics,
        })
    }

    /// Builds the monthly income and expenses of a period, optionally valued
    /// in one commodity at a single date.
    pub fn cash_flow(&self, query: CashFlowQuery) -> Result<CashFlowResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        validate_valuation(&journal, query.valuation.as_ref())?;

        let mut cash_flow = monthly_flow(&journal, query.period, &query.classification);
        let valuation = match query.valuation.as_ref() {
            Some(valuation) => {
                let mut valuator = Valuator::new(&journal, valuation.target.clone(), valuation.at);
                for month in &mut cash_flow.months {
                    convert_flow(&mut month.flow, &mut valuator)?;
                }
                convert_flow(&mut cash_flow.totals, &mut valuator)?;
                Some(valuator.valuation())
            }
            None => None,
        };

        Ok(CashFlowResult {
            cash_flow,
            valuation,
            diagnostics,
        })
    }

    /// Builds assets, liabilities and net worth at several dates, with the
    /// net-worth change between consecutive points.
    ///
    /// When a valuation commodity is requested, each point is valued at the
    /// query's `at` date, or at its own date otherwise, and the change is
    /// computed from the valued amounts.
    pub fn net_worth(&self, query: NetWorthQuery) -> Result<NetWorthResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;

        let mut points: Vec<NetWorthPoint> = Vec::with_capacity(query.dates.len());
        for date in query.dates {
            let mut value = net_worth(&journal, date, &query.classification);
            let valuation = match &query.target {
                Some(target) => {
                    let request = ValuationRequest {
                        target: target.clone(),
                        at: query.at.unwrap_or(date.date()),
                    };
                    validate_valuation(&journal, Some(&request))?;
                    let mut valuator = Valuator::new(&journal, request.target, request.at);
                    value.assets = valuator.convert_amounts(&value.assets)?;
                    value.liabilities = valuator.convert_amounts(&value.liabilities)?;
                    value.net_worth = valuator.convert_amounts(&value.net_worth)?;
                    Some(valuator.valuation())
                }
                None => None,
            };
            let change = points
                .last()
                .map(|previous| net_worth_change(&previous.value.net_worth, &value.net_worth));
            points.push(NetWorthPoint {
                date,
                value,
                change,
                valuation,
            });
        }

        Ok(NetWorthResult {
            points,
            diagnostics,
        })
    }

    /// Builds daily income and expense activity, optionally valued in one commodity.
    pub fn daily_flow(&self, query: DailyFlowQuery) -> Result<DailyFlowResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        validate_valuation(&journal, query.valuation.as_ref())?;

        let mut days = daily_flow(&journal, query.period, &query.classification);
        let valuation = match query.valuation.as_ref() {
            Some(valuation) => {
                let mut valuator = Valuator::new(&journal, valuation.target.clone(), valuation.at);
                for day in &mut days {
                    day.income = valuator.convert_amounts(&day.income)?;
                    day.expenses = valuator.convert_amounts(&day.expenses)?;
                    day.net = valuator.convert_amounts(&day.net)?;
                }
                Some(valuator.valuation())
            }
            None => None,
        };

        Ok(DailyFlowResult {
            days,
            valuation,
            diagnostics,
        })
    }

    /// Builds an expenses report and, optionally, a period comparison.
    pub fn expenses(&self, query: ExpensesQuery) -> Result<ExpensesResult, ApplicationError> {
        validate_expenses_query(&query)?;
        let (journal, diagnostics) = self.ready_journal()?;
        validate_valuation(&journal, query.valuation.as_ref())?;

        let mut current = expense_breakdown_with_options(
            &journal,
            query.period,
            &query.classification,
            query.grouping,
            &query.options,
        );
        value_report(&mut current, &journal, query.valuation.as_ref())?;

        let comparison = query
            .comparison
            .map(|comparison| -> Result<_, ApplicationError> {
                let mut previous = expense_breakdown_with_options(
                    &journal,
                    comparison.period,
                    &query.classification,
                    query.grouping,
                    &query.options,
                );
                value_report(&mut previous, &journal, query.valuation.as_ref())?;
                Ok(compare_reports(
                    &current,
                    &previous,
                    comparison.direction,
                    comparison.mode,
                ))
            })
            .transpose()?;

        Ok(ExpensesResult {
            current,
            comparison,
            diagnostics,
        })
    }

    /// Builds a register listing, applying valuation to amounts and balances.
    pub fn register(&self, query: RegisterQuery) -> Result<RegisterResult, ApplicationError> {
        let (journal, diagnostics) = self.ready_journal()?;
        validate_valuation(&journal, query.valuation.as_ref())?;

        let mut entries = register(&journal, &query.filter);
        let valuation = value_register(&mut entries, &journal, query.valuation.as_ref())?;

        Ok(RegisterResult {
            entries,
            valuation,
            diagnostics,
        })
    }

    /// Ensures that the configured backend advertises read support.
    fn require_read(&self) -> Result<(), ApplicationError> {
        if self.reader.capabilities().supports(Capability::Read) {
            Ok(())
        } else {
            Err(ApplicationError::CapabilityUnavailable {
                capability: Capability::Read,
            })
        }
    }

    /// Loads a validated journal or converts backend unavailability to an error.
    fn ready_journal(&self) -> Result<(pactole_core::Journal, Vec<Diagnostic>), ApplicationError> {
        self.require_read()?;
        match self.reader.snapshot()? {
            LedgerSnapshot::Ready {
                journal,
                revision: _,
                diagnostics,
            } => Ok((journal, diagnostics)),
            LedgerSnapshot::Unavailable { diagnostics } => {
                Err(ApplicationError::LedgerUnavailable { diagnostics })
            }
        }
    }
}

/// Builds one balance report from an already loaded journal snapshot.
fn build_balance(
    journal: &pactole_core::Journal,
    diagnostics: Vec<Diagnostic>,
    query: BalanceQuery,
) -> Result<BalanceResult, ApplicationError> {
    validate_valuation(journal, query.valuation.as_ref())?;
    let mut report = balance_sheet(journal, query.as_of, &query.classification, query.grouping);
    value_report(&mut report, journal, query.valuation.as_ref())?;
    Ok(BalanceResult {
        report,
        diagnostics,
    })
}

/// Filters warnings from diagnostics when the query does not request them.
fn filter_diagnostics(diagnostics: &[Diagnostic], include_warnings: bool) -> Vec<Diagnostic> {
    diagnostics
        .iter()
        .filter(|diagnostic| include_warnings || diagnostic.is_error())
        .cloned()
        .collect()
}

/// Validates combinations of expense grouping, comparison and options.
fn validate_expenses_query(query: &ExpensesQuery) -> Result<(), ApplicationError> {
    if query.comparison.is_some() && matches!(query.grouping, ExpenseGrouping::Month) {
        return Err(InvalidQuery::ComparisonByMonth.into());
    }
    if query.comparison.is_some()
        && (query.options.include_uncategorized || query.options.include_inactive)
    {
        return Err(InvalidQuery::ComparisonWithExpenseOptions.into());
    }
    if let Some(comparison) = &query.comparison
        && !periods_have_same_length(query.period, comparison.period)
    {
        return Err(InvalidQuery::ComparisonPeriodsHaveDifferentLengths.into());
    }
    Ok(())
}

/// Checks that a requested valuation commodity is declared in the journal.
fn validate_valuation(
    journal: &pactole_core::Journal,
    valuation: Option<&ValuationRequest>,
) -> Result<(), ApplicationError> {
    let Some(valuation) = valuation else {
        return Ok(());
    };

    if journal.entries().iter().any(|entry| {
        matches!(
            entry,
            pactole_core::Entry::Commodity(declaration) if declaration.name == valuation.target
        )
    }) {
        Ok(())
    } else {
        Err(InvalidQuery::UndeclaredValuationCommodity(valuation.target.to_string()).into())
    }
}

/// Applies the requested market-price valuation to a report.
fn value_report(
    report: &mut Report,
    journal: &pactole_core::Journal,
    valuation: Option<&ValuationRequest>,
) -> Result<(), ApplicationError> {
    let Some(valuation) = valuation else {
        return Ok(());
    };
    let mut valuator = Valuator::new(journal, valuation.target.clone(), valuation.at);
    report.value_in(&mut valuator)?;
    Ok(())
}

/// Values income, expenses and net result with the same valuator.
fn convert_flow(flow: &mut FlowAmounts, valuator: &mut Valuator) -> Result<(), ApplicationError> {
    flow.income = valuator.convert_amounts(&flow.income)?;
    flow.expenses = valuator.convert_amounts(&flow.expenses)?;
    flow.net = valuator.convert_amounts(&flow.net)?;
    Ok(())
}

/// Applies the requested valuation to every register entry.
fn value_register(
    entries: &mut [RegisterEntry],
    journal: &pactole_core::Journal,
    valuation: Option<&ValuationRequest>,
) -> Result<Option<pactole_core::Valuation>, ApplicationError> {
    let Some(valuation) = valuation else {
        return Ok(None);
    };
    let mut valuator = Valuator::new(journal, valuation.target.clone(), valuation.at);

    for entry in entries {
        if let Some(amount) = &entry.amount {
            let mut amounts = Amounts::new();
            amounts.add(amount);
            entry.amount =
                valuator
                    .convert_amounts(&amounts)?
                    .iter()
                    .next()
                    .map(|(commodity, number)| pactole_core::Amount {
                        commodity: commodity.clone(),
                        number,
                    });
        }

        let mut balance = Amounts::new();
        for (commodity, number) in &entry.balance {
            balance.add(&pactole_core::Amount {
                commodity: commodity.clone(),
                number: *number,
            });
        }
        entry.balance = valuator
            .convert_amounts(&balance)?
            .iter()
            .map(|(commodity, number)| (commodity.clone(), number))
            .collect();
    }

    Ok(Some(valuator.valuation()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BackendCapabilities, BackendError, LedgerSnapshot, LedgerWriter, Revision, WriteRequest,
        WriteResult, WriteTarget,
    };
    use chrono::NaiveDate;
    use pactole_core::{
        AccountClassification, AccountGrouping, Entry, Journal, Metadata, Open, Transaction,
        TransactionStatus,
    };

    struct FakeReader {
        snapshot: LedgerSnapshot,
    }

    impl LedgerReader for FakeReader {
        fn capabilities(&self) -> BackendCapabilities {
            BackendCapabilities::read_only()
        }

        fn snapshot(&self) -> Result<LedgerSnapshot, BackendError> {
            Ok(self.snapshot.clone())
        }
    }

    struct FakeWriter;

    impl LedgerWriter for FakeWriter {
        fn capabilities(&self) -> BackendCapabilities {
            BackendCapabilities::new(true, true, true, false).unwrap()
        }

        fn write(&mut self, request: WriteRequest) -> Result<WriteResult, crate::WriteError> {
            let WriteRequest::Transaction(request) = request;
            Ok(WriteResult {
                entry_id: None,
                revision: Revision(String::from("next")),
                target: request.target,
                diagnostics: vec![],
            })
        }
    }

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()
    }

    fn journal() -> Journal {
        Journal {
            entries: vec![Entry::Open(Open {
                date: date(),
                account: pactole_core::AccountName::new("Assets:Checking").unwrap(),
                commodities: vec![],
                description: None,
                meta: Metadata::default(),
            })],
        }
    }

    fn transaction() -> Transaction {
        Transaction {
            date: date(),
            effective_date: None,
            status: TransactionStatus::Uncleared,
            payee: None,
            narration: Some(String::from("write test")),
            postings: vec![],
            tags: vec![],
            links: vec![],
            reference: None,
            meta: Metadata::default(),
        }
    }

    #[test]
    fn balance_delegates_to_core_with_a_fake_reader() {
        let application = Application::new(FakeReader {
            snapshot: LedgerSnapshot::Ready {
                journal: journal(),
                revision: Revision(String::from("initial")),
                diagnostics: vec![],
            },
        });

        let result = application
            .balance(BalanceQuery {
                as_of: date().into(),
                grouping: AccountGrouping::Full,
                classification: AccountClassification::default(),
                valuation: None,
            })
            .unwrap();

        assert_eq!(result.report.title, "Balance sheet");
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn unavailable_snapshot_returns_its_diagnostics() {
        let application = Application::new(FakeReader {
            snapshot: LedgerSnapshot::Unavailable {
                diagnostics: vec![],
            },
        });

        let error = application
            .balance(BalanceQuery {
                as_of: date().into(),
                grouping: AccountGrouping::Exact,
                classification: AccountClassification::default(),
                valuation: None,
            })
            .unwrap_err();

        assert!(matches!(error, ApplicationError::LedgerUnavailable { .. }));
    }

    #[test]
    fn writable_application_validates_before_calling_the_writer() {
        let mut application = WritableApplication::new(
            FakeReader {
                snapshot: LedgerSnapshot::Ready {
                    journal: journal(),
                    revision: Revision(String::from("initial")),
                    diagnostics: vec![],
                },
            },
            FakeWriter,
        );

        let result = application
            .write_transaction(crate::WriteTransactionRequest {
                transaction: transaction(),
                target: WriteTarget::Default,
                expected_revision: None,
                options: crate::WriteOptions::default(),
            })
            .unwrap();

        assert_eq!(result.revision, Revision(String::from("next")));
    }

    #[test]
    fn writable_application_rejects_a_read_only_writer() {
        struct ReadOnlyWriter;

        impl LedgerWriter for ReadOnlyWriter {
            fn capabilities(&self) -> BackendCapabilities {
                BackendCapabilities::read_only()
            }

            fn write(&mut self, _request: WriteRequest) -> Result<WriteResult, crate::WriteError> {
                unreachable!("read-only writers must be rejected before writing")
            }
        }

        let mut application = WritableApplication::new(
            FakeReader {
                snapshot: LedgerSnapshot::Unavailable {
                    diagnostics: vec![],
                },
            },
            ReadOnlyWriter,
        );

        let error = application
            .write_transaction(crate::WriteTransactionRequest {
                transaction: transaction(),
                target: WriteTarget::Default,
                expected_revision: None,
                options: crate::WriteOptions::default(),
            })
            .unwrap_err();

        assert!(matches!(
            error,
            ApplicationError::CapabilityUnavailable {
                capability: Capability::Write
            }
        ));
    }

    #[test]
    fn accounts_lists_the_declared_accounts() {
        let application = Application::new(FakeReader {
            snapshot: LedgerSnapshot::Ready {
                journal: journal(),
                revision: Revision(String::from("initial")),
                diagnostics: vec![],
            },
        });

        let result = application.accounts().unwrap();

        assert_eq!(result.accounts.len(), 1);
        assert_eq!(result.accounts[0].name.as_str(), "Assets:Checking");
        assert_eq!(result.accounts[0].opened, date());
        assert_eq!(result.accounts[0].closed, None);
    }

    #[test]
    fn cash_flow_and_net_worth_follow_the_journal() {
        let eur = pactole_core::CommodityName::new("EUR").unwrap();
        let posting = |account: &str, number: i64| pactole_core::Posting {
            account: pactole_core::AccountName::new(account).unwrap(),
            amount: Some(pactole_core::Amount {
                number: rust_decimal::Decimal::new(number, 0),
                commodity: eur.clone(),
            }),
            transaction_cost: None,
            meta: Metadata::default(),
        };
        let mut salary = transaction();
        salary.postings = vec![
            posting("Assets:Checking", 100),
            posting("Income:Salary", -100),
        ];
        let mut card = transaction();
        card.date = date().succ_opt().unwrap();
        card.postings = vec![
            posting("Expenses:Food", 30),
            posting("Liabilities:Card", -30),
        ];
        let application = Application::new(FakeReader {
            snapshot: LedgerSnapshot::Ready {
                journal: Journal {
                    entries: vec![Entry::Transaction(salary), Entry::Transaction(card)],
                },
                revision: Revision(String::from("initial")),
                diagnostics: vec![],
            },
        });

        let flow = application
            .cash_flow(CashFlowQuery {
                period: pactole_core::Period::new(date(), date().succ_opt().unwrap()).unwrap(),
                classification: AccountClassification::default(),
                valuation: None,
            })
            .unwrap();
        assert_eq!(flow.cash_flow.months.len(), 1);
        assert_eq!(
            flow.cash_flow.totals.net.get(&eur),
            Some(rust_decimal::Decimal::new(70, 0))
        );

        let worth = application
            .net_worth(NetWorthQuery {
                dates: vec![
                    pactole_core::ReferenceDate::new(date()),
                    pactole_core::ReferenceDate::new(date().succ_opt().unwrap()),
                ],
                classification: AccountClassification::default(),
                target: None,
                at: None,
            })
            .unwrap();
        assert_eq!(worth.points[0].change, None);
        assert_eq!(
            worth.points[1].value.net_worth.get(&eur),
            Some(rust_decimal::Decimal::new(70, 0))
        );
        assert_eq!(
            worth.points[1]
                .change
                .as_ref()
                .and_then(|change| change.get(&eur)),
            Some(rust_decimal::Decimal::new(-30, 0))
        );
    }

    #[test]
    fn daily_flow_reports_income_and_expenses_per_day() {
        let eur = pactole_core::CommodityName::new("EUR").unwrap();
        let posting = |account: &str, number: i64| pactole_core::Posting {
            account: pactole_core::AccountName::new(account).unwrap(),
            amount: Some(pactole_core::Amount {
                number: rust_decimal::Decimal::new(number, 0),
                commodity: eur.clone(),
            }),
            transaction_cost: None,
            meta: Metadata::default(),
        };
        let mut salary = transaction();
        salary.postings = vec![
            posting("Assets:Checking", 100),
            posting("Income:Salary", -100),
        ];
        let mut rent = transaction();
        rent.postings = vec![
            posting("Expenses:Rent", 30),
            posting("Assets:Checking", -30),
        ];
        let application = Application::new(FakeReader {
            snapshot: LedgerSnapshot::Ready {
                journal: Journal {
                    entries: vec![Entry::Transaction(salary), Entry::Transaction(rent)],
                },
                revision: Revision(String::from("initial")),
                diagnostics: vec![],
            },
        });

        let result = application
            .daily_flow(DailyFlowQuery {
                period: pactole_core::Period::single(date()),
                classification: AccountClassification::default(),
                valuation: None,
            })
            .unwrap();

        assert_eq!(result.days.len(), 1);
        assert_eq!(
            result.days[0].income.get(&eur),
            Some(rust_decimal::Decimal::new(100, 0))
        );
        assert_eq!(
            result.days[0].expenses.get(&eur),
            Some(rust_decimal::Decimal::new(30, 0))
        );
        assert_eq!(
            result.days[0].net.get(&eur),
            Some(rust_decimal::Decimal::new(70, 0))
        );
        assert!(result.valuation.is_none());
    }
}
