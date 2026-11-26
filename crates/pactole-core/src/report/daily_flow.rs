use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::models::{Amount, Entry, Journal};

use super::balance_sheet::{AccountClassification, Category, root};
use super::{Amounts, Period};

/// Income, expenses and net result for one calendar day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyFlowDay {
    /// Calendar day of the activity.
    pub date: NaiveDate,
    /// Income, represented as a positive amount.
    pub income: Amounts,
    /// Expenses, represented as a positive amount.
    pub expenses: Amounts,
    /// Net result (`income - expenses`).
    pub net: Amounts,
}

/// Builds daily income and expense activity for an inclusive period.
pub fn daily_flow(
    journal: &Journal,
    period: Period,
    classification: &AccountClassification,
) -> Vec<DailyFlowDay> {
    let mut days: BTreeMap<NaiveDate, (Amounts, Amounts)> = BTreeMap::new();

    for entry in journal.entries() {
        let Entry::Transaction(transaction) = entry else {
            continue;
        };
        if !period.contains(transaction.date) {
            continue;
        }

        let (income, expenses) = days
            .entry(transaction.date)
            .or_insert_with(|| (Amounts::new(), Amounts::new()));
        for posting in &transaction.postings {
            let Some(amount) = &posting.amount else {
                continue;
            };
            match classification.category(root(&posting.account)) {
                Category::Income => income.add(&Amount {
                    number: -amount.number,
                    commodity: amount.commodity.clone(),
                }),
                Category::Expenses => expenses.add(amount),
                _ => {}
            }
        }
    }

    days.into_iter()
        .map(|(date, (income, expenses))| {
            let mut net = income.clone();
            for (commodity, number) in expenses.iter() {
                net.add(&Amount {
                    number: -number,
                    commodity: commodity.clone(),
                });
            }
            DailyFlowDay {
                date,
                income,
                expenses,
                net,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AccountName, Metadata, Posting, Transaction, TransactionStatus};
    use rust_decimal::Decimal;

    fn account(value: &str) -> AccountName {
        AccountName::new(value).unwrap()
    }
    fn commodity(value: &str) -> crate::models::CommodityName {
        crate::models::CommodityName::new(value).unwrap()
    }
    fn posting(account_name: &str, number: &str, currency: &str) -> Posting {
        Posting {
            account: account(account_name),
            amount: Some(Amount {
                number: number.parse::<Decimal>().unwrap(),
                commodity: commodity(currency),
            }),
            transaction_cost: None,
            meta: Metadata::default(),
        }
    }
    fn transaction(date: (i32, u32, u32), postings: Vec<Posting>) -> Entry {
        Entry::Transaction(Transaction {
            date: NaiveDate::from_ymd_opt(date.0, date.1, date.2).unwrap(),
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
    fn separates_income_expenses_and_ignores_transfers() {
        let journal = Journal {
            entries: vec![
                transaction(
                    (2026, 1, 2),
                    vec![
                        posting("Assets:Bank", "100", "EUR"),
                        posting("Income:Salary", "-100", "EUR"),
                    ],
                ),
                transaction(
                    (2026, 1, 3),
                    vec![
                        posting("Expenses:Rent", "30", "EUR"),
                        posting("Assets:Bank", "-30", "EUR"),
                    ],
                ),
                transaction(
                    (2026, 1, 4),
                    vec![
                        posting("Assets:Bank", "20", "EUR"),
                        posting("Assets:Savings", "-20", "EUR"),
                    ],
                ),
            ],
        };
        let days = daily_flow(
            &journal,
            Period::new(
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            )
            .unwrap(),
            &AccountClassification::default(),
        );
        assert_eq!(days.len(), 3);
        assert_eq!(
            days[0].income.get(&commodity("EUR")),
            Some(Decimal::new(100, 0))
        );
        assert_eq!(
            days[1].expenses.get(&commodity("EUR")),
            Some(Decimal::new(30, 0))
        );
        assert!(days[2].income.is_empty() && days[2].expenses.is_empty() && days[2].net.is_empty());
    }

    #[test]
    fn keeps_commodities_separate() {
        let journal = Journal {
            entries: vec![transaction(
                (2026, 1, 2),
                vec![
                    posting("Income:Salary", "-100", "EUR"),
                    posting("Expenses:Travel", "20", "USD"),
                ],
            )],
        };
        let days = daily_flow(
            &journal,
            Period::single(NaiveDate::from_ymd_opt(2026, 1, 2).unwrap()),
            &AccountClassification::default(),
        );
        assert_eq!(
            days[0].income.get(&commodity("EUR")),
            Some(Decimal::new(100, 0))
        );
        assert_eq!(
            days[0].expenses.get(&commodity("USD")),
            Some(Decimal::new(20, 0))
        );
        assert_eq!(
            days[0].net.get(&commodity("EUR")),
            Some(Decimal::new(100, 0))
        );
        assert_eq!(
            days[0].net.get(&commodity("USD")),
            Some(Decimal::new(-20, 0))
        );
    }
}
