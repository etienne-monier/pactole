use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::models::{AccountName, Entry, Journal};

/// One account declared by an `open` directive, with its lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountDeclaration {
    /// Declared account.
    pub name: AccountName,
    /// Date of the `open` directive.
    pub opened: NaiveDate,
    /// Date of the `close` directive, when the account was closed.
    pub closed: Option<NaiveDate>,
}

/// Lists every account opened in the journal, sorted by name.
///
/// When a journal opens or closes an account more than once (which
/// validation reports), the earliest opening and the latest closing are kept.
pub fn declared_accounts(journal: &Journal) -> Vec<AccountDeclaration> {
    let mut accounts: BTreeMap<String, AccountDeclaration> = BTreeMap::new();
    for entry in journal.entries() {
        if let Entry::Open(open) = entry {
            accounts
                .entry(open.account.as_str().to_string())
                .and_modify(|account| account.opened = account.opened.min(open.date))
                .or_insert_with(|| AccountDeclaration {
                    name: open.account.clone(),
                    opened: open.date,
                    closed: None,
                });
        }
    }
    for entry in journal.entries() {
        if let Entry::Close(close) = entry
            && let Some(account) = accounts.get_mut(close.account.as_str())
        {
            account.closed = Some(
                account
                    .closed
                    .map_or(close.date, |date| date.max(close.date)),
            );
        }
    }
    accounts.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Close, Metadata, Open};

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, day).unwrap()
    }

    fn open(day: u32, account: &str) -> Entry {
        Entry::Open(Open {
            date: date(day),
            account: AccountName::new(account).unwrap(),
            commodities: vec![],
            description: None,
            meta: Metadata::default(),
        })
    }

    fn close(day: u32, account: &str) -> Entry {
        Entry::Close(Close {
            date: date(day),
            account: AccountName::new(account).unwrap(),
            meta: Metadata::default(),
        })
    }

    #[test]
    fn lists_opened_accounts_sorted_with_their_closing_date() {
        let journal = Journal {
            entries: vec![
                open(1, "Expenses:Food"),
                open(1, "Assets:Checking"),
                open(1, "Equity:Opening"),
                close(2, "Equity:Opening"),
            ],
        };

        let accounts = declared_accounts(&journal);

        let names: Vec<&str> = accounts
            .iter()
            .map(|account| account.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["Assets:Checking", "Equity:Opening", "Expenses:Food"]
        );
        assert_eq!(accounts[0].opened, date(1));
        assert_eq!(accounts[0].closed, None);
        assert_eq!(accounts[1].closed, Some(date(2)));
    }

    #[test]
    fn ignores_closing_an_account_that_was_never_opened() {
        let journal = Journal {
            entries: vec![open(1, "Assets:Checking"), close(3, "Assets:Savings")],
        };

        let accounts = declared_accounts(&journal);

        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].name.as_str(), "Assets:Checking");
    }

    #[test]
    fn keeps_the_earliest_opening_of_a_duplicated_declaration() {
        let journal = Journal {
            entries: vec![open(5, "Assets:Checking"), open(2, "Assets:Checking")],
        };

        assert_eq!(declared_accounts(&journal)[0].opened, date(2));
    }
}
