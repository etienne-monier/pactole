use crate::models::Journal;

use super::balance_sheet::{AccountClassification, Category, root};
use super::{AccountBalances, Amounts, ReferenceDate, ReportScope};

/// Assets, liabilities and net worth at a reference date.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetWorth {
    /// Balance of the asset accounts.
    pub assets: Amounts,
    /// Balance of the liability accounts, presented as a positive amount
    /// (their credit balance), like the balance sheet.
    pub liabilities: Amounts,
    /// Net worth (`assets - liabilities`).
    pub net_worth: Amounts,
}

/// Computes assets, liabilities and net worth as of `as_of`.
///
/// Unlike the equity section of the balance sheet, the net worth only depends
/// on the asset and liability accounts, so it stays correct when some account
/// roots are unclassified. Commodities are kept separate.
pub fn net_worth(
    journal: &Journal,
    as_of: ReferenceDate,
    classification: &AccountClassification,
) -> NetWorth {
    let balances = AccountBalances::from_journal(journal, ReportScope::AsOf(as_of));
    let mut value = NetWorth::default();
    for (account, amounts) in balances.iter() {
        match classification.category(root(account)) {
            Category::Assets => value.assets.merge(amounts),
            Category::Liabilities => {
                let mut owed = amounts.clone();
                owed.negate();
                value.liabilities.merge(&owed);
            }
            _ => {}
        }
    }
    value.net_worth = value.assets.clone();
    let mut owed = value.liabilities.clone();
    owed.negate();
    value.net_worth.merge(&owed);
    value.assets.retain_non_zero();
    value.liabilities.retain_non_zero();
    value.net_worth.retain_non_zero();
    value
}

/// Returns `current - previous`, per commodity.
pub fn net_worth_change(previous: &Amounts, current: &Amounts) -> Amounts {
    let mut change = current.clone();
    let mut removed = previous.clone();
    removed.negate();
    change.merge(&removed);
    change.retain_non_zero();
    change
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        AccountName, Amount, CommodityName, Entry, Metadata, Posting, Transaction,
        TransactionStatus,
    };
    use chrono::NaiveDate;
    use rust_decimal::Decimal;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, day).unwrap()
    }

    fn eur() -> CommodityName {
        CommodityName::new("EUR").unwrap()
    }

    fn posting(account: &str, number: i64) -> Posting {
        Posting {
            account: AccountName::new(account).unwrap(),
            amount: Some(Amount {
                number: Decimal::new(number, 0),
                commodity: eur(),
            }),
            transaction_cost: None,
            meta: Metadata::default(),
        }
    }

    fn transaction(day: u32, postings: Vec<Posting>) -> Entry {
        Entry::Transaction(Transaction {
            date: date(day),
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

    fn journal() -> Journal {
        Journal {
            entries: vec![
                transaction(
                    1,
                    vec![
                        posting("Assets:Bank", 1000),
                        posting("Equity:Opening", -1000),
                    ],
                ),
                transaction(
                    2,
                    vec![
                        posting("Expenses:Food", 200),
                        posting("Liabilities:Card", -200),
                    ],
                ),
                transaction(
                    3,
                    vec![posting("Other:Thing", 50), posting("Assets:Bank", -50)],
                ),
            ],
        }
    }

    #[test]
    fn net_worth_is_assets_minus_liabilities() {
        let value = net_worth(
            &journal(),
            ReferenceDate::new(date(3)),
            &AccountClassification::default(),
        );

        assert_eq!(value.assets.get(&eur()), Some(Decimal::new(950, 0)));
        assert_eq!(value.liabilities.get(&eur()), Some(Decimal::new(200, 0)));
        // The unclassified `Other:Thing` does not count: 950 - 200.
        assert_eq!(value.net_worth.get(&eur()), Some(Decimal::new(750, 0)));
    }

    #[test]
    fn the_change_is_the_difference_between_two_net_worths() {
        let classification = AccountClassification::default();
        let first = net_worth(&journal(), ReferenceDate::new(date(1)), &classification);
        let second = net_worth(&journal(), ReferenceDate::new(date(2)), &classification);

        let change = net_worth_change(&first.net_worth, &second.net_worth);

        assert_eq!(change.get(&eur()), Some(Decimal::new(-200, 0)));
        assert!(net_worth_change(&first.net_worth, &first.net_worth).is_empty());
    }
}
