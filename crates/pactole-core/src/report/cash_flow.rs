use std::collections::BTreeMap;

use jiff::civil::Date;
use rust_decimal::Decimal;

use crate::models::{CommodityName, Journal};

use super::balance_sheet::AccountClassification;
use super::{Amounts, Period, daily_flow};

/// Income, expenses and net result of a span of time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlowAmounts {
    /// Income, represented as a positive amount.
    pub income: Amounts,
    /// Expenses, represented as a positive amount.
    pub expenses: Amounts,
    /// Net result (`income - expenses`).
    pub net: Amounts,
}

impl FlowAmounts {
    /// Adds the amounts of `other` to these amounts, per commodity.
    pub fn merge(&mut self, other: &Self) {
        self.income.merge(&other.income);
        self.expenses.merge(&other.expenses);
        self.net.merge(&other.net);
    }

    /// Returns the savings rate per commodity, in percent, rounded to one
    /// decimal place: `net / income × 100`.
    ///
    /// A commodity without positive income has no rate, and neither has a
    /// rate that cannot be represented exactly before rounding.
    pub fn savings_rate(&self) -> BTreeMap<CommodityName, Decimal> {
        self.income
            .iter()
            .filter(|(_, income)| income.is_sign_positive() && !income.is_zero())
            .filter_map(|(commodity, income)| {
                let net = self.net.get(commodity).unwrap_or_default();
                let rate = net
                    .checked_mul(Decimal::ONE_HUNDRED)?
                    .checked_div(income)?
                    .round_dp(1)
                    .normalize();
                Some((commodity.clone(), rate))
            })
            .collect()
    }
}

/// Income and expenses of one calendar month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthFlow {
    /// Calendar year of the month.
    pub year: i32,
    /// Calendar month, from 1 to 12.
    pub month: u32,
    /// First day of the month covered by the requested period.
    pub start: Date,
    /// Last day of the month covered by the requested period.
    pub end: Date,
    /// Income, expenses and net result of the month.
    pub flow: FlowAmounts,
}

/// Monthly income and expenses of a period, with their totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashFlow {
    /// Every calendar month touched by the period, in chronological order,
    /// including months without any activity.
    pub months: Vec<MonthFlow>,
    /// Totals over the whole period.
    pub totals: FlowAmounts,
}

/// Builds the monthly income and expenses of an inclusive period.
///
/// Like [`daily_flow`], only postings classified as income or expenses count,
/// so transfers between balance-sheet accounts are ignored. The first and last
/// months are bounded by the period.
pub fn monthly_flow(
    journal: &Journal,
    period: Period,
    classification: &AccountClassification,
) -> CashFlow {
    let mut months = empty_months(period);
    for day in daily_flow(journal, period, classification) {
        let key = (
            i32::from(day.date.year()),
            u32::from(day.date.month() as u8),
        );
        if let Some(month) = months
            .iter_mut()
            .find(|month| (month.year, month.month) == key)
        {
            month.flow.merge(&FlowAmounts {
                income: day.income,
                expenses: day.expenses,
                net: day.net,
            });
        }
    }

    let mut totals = FlowAmounts::default();
    for month in &months {
        totals.merge(&month.flow);
    }
    CashFlow { months, totals }
}

/// Lists every calendar month touched by `period`, bounded by the period.
fn empty_months(period: Period) -> Vec<MonthFlow> {
    let mut months = Vec::new();
    let mut start = period.start();
    loop {
        let next = first_of_next_month(start);
        let end = next
            .and_then(|next| next.yesterday().ok())
            .map_or(period.end(), |last| last.min(period.end()));
        months.push(MonthFlow {
            year: i32::from(start.year()),
            month: u32::from(start.month() as u8),
            start,
            end,
            flow: FlowAmounts::default(),
        });
        match next {
            Some(next) if next <= period.end() => start = next,
            _ => break,
        }
    }
    months
}

/// Returns the first day of the month following `date`.
fn first_of_next_month(date: Date) -> Option<Date> {
    if date.month() == 12 {
        Date::new(date.year() + 1, 1, 1).ok()
    } else {
        Date::new(date.year(), date.month() + 1, 1).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        AccountName, Amount, Entry, Metadata, Posting, Transaction, TransactionStatus,
    };

    /// Builds flow amounts from income and expenses, deriving the net result.
    fn flow(income: &[Amount], expenses: &[Amount]) -> FlowAmounts {
        let mut flow = FlowAmounts::default();
        for amount in income {
            flow.income.add(amount);
            flow.net.add(amount);
        }
        for amount in expenses {
            flow.expenses.add(amount);
            flow.net.add(&Amount {
                number: -amount.number,
                commodity: amount.commodity.clone(),
            });
        }
        flow
    }

    fn date(year: i32, month: u32, day: u32) -> Date {
        Date::new(year as i16, month as i8, day as i8).unwrap()
    }

    fn commodity(value: &str) -> CommodityName {
        CommodityName::new(value).unwrap()
    }

    fn amount(number: i64, currency: &str) -> Amount {
        Amount {
            number: Decimal::new(number, 0),
            commodity: commodity(currency),
        }
    }

    fn posting(account: &str, number: i64, currency: &str) -> Posting {
        Posting {
            account: AccountName::new(account).unwrap(),
            amount: Some(amount(number, currency)),
            transaction_cost: None,
            meta: Metadata::default(),
        }
    }

    fn transaction(on: Date, postings: Vec<Posting>) -> Entry {
        Entry::Transaction(Transaction {
            date: on,
            effective_date: None,
            status: TransactionStatus::Cleared,
            payee: None,
            narration: None,
            postings,
            tags: vec![],
            links: vec![],
            reference: None,
            meta: Metadata::default(),
        })
    }

    #[test]
    fn lists_every_month_of_the_period_including_empty_ones() {
        let journal = Journal {
            entries: vec![
                transaction(
                    date(2025, 12, 5),
                    vec![
                        posting("Assets:Bank", 100, "EUR"),
                        posting("Income:Salary", -100, "EUR"),
                    ],
                ),
                transaction(
                    date(2026, 2, 10),
                    vec![
                        posting("Expenses:Rent", 40, "EUR"),
                        posting("Assets:Bank", -40, "EUR"),
                    ],
                ),
            ],
        };

        let cash_flow = monthly_flow(
            &journal,
            Period::new(date(2025, 12, 3), date(2026, 2, 20)).unwrap(),
            &AccountClassification::default(),
        );

        let months: Vec<_> = cash_flow
            .months
            .iter()
            .map(|month| (month.year, month.month, month.start, month.end))
            .collect();
        assert_eq!(
            months,
            [
                (2025, 12, date(2025, 12, 3), date(2025, 12, 31)),
                (2026, 1, date(2026, 1, 1), date(2026, 1, 31)),
                (2026, 2, date(2026, 2, 1), date(2026, 2, 20)),
            ]
        );
        let eur = commodity("EUR");
        assert_eq!(
            cash_flow.months[0].flow.income.get(&eur),
            Some(Decimal::new(100, 0))
        );
        assert!(cash_flow.months[1].flow.income.is_empty());
        assert_eq!(
            cash_flow.months[2].flow.expenses.get(&eur),
            Some(Decimal::new(40, 0))
        );
        assert_eq!(cash_flow.totals.net.get(&eur), Some(Decimal::new(60, 0)));
    }

    #[test]
    fn computes_the_savings_rate_per_commodity() {
        let flow = flow(
            &[amount(3000, "EUR"), amount(100, "USD")],
            &[amount(2000, "EUR"), amount(150, "USD"), amount(10, "GBP")],
        );

        let rates = flow.savings_rate();

        assert_eq!(rates.get(&commodity("EUR")), Some(&Decimal::new(333, 1)));
        assert_eq!(rates.get(&commodity("USD")), Some(&Decimal::new(-50, 0)));
        assert_eq!(rates.get(&commodity("GBP")), None);
    }

    #[test]
    fn has_no_savings_rate_without_income() {
        let flow = flow(&[amount(0, "EUR")], &[amount(20, "EUR")]);

        assert!(flow.savings_rate().is_empty());
    }
}
