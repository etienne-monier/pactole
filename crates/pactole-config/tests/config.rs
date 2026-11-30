use std::path::{Path, PathBuf};

use pactole_config::{
    Config, ConfigError, Direction, ImportDateField, Overrides, Source, ValidationLevel,
};

fn source<'a>(contents: &'a str) -> Source<'a> {
    Source {
        path: Path::new("<test>"),
        contents,
    }
}

fn resolve(contents: &str) -> Result<Config, ConfigError> {
    Config::resolve(&[source(contents)], &Overrides::default())
}

#[test]
fn empty_layers_yield_defaults() {
    let config = resolve("").unwrap();

    assert_eq!(config.validation.payee, ValidationLevel::Error);
    // Unused declarations are a cleanup hint: a warning by default, unlike
    // the undeclared-payee check.
    assert_eq!(config.validation.unused, ValidationLevel::Warning);
    assert_eq!(config.format.posting_width, 50);
    assert_eq!(config.import, None);
    assert!(config.declaration.is_empty());
    assert!(config.reports.is_empty());
}

#[test]
fn resolves_default_and_currency_decimal_places() {
    let config =
        resolve("[format]\ndefault_decimal_places = 3\n[format.currencies]\nEUR = 2\nJPY = 0\n")
            .unwrap();

    assert_eq!(config.format.default_decimal_places, 3);
    assert_eq!(config.format.decimal_places("EUR"), 2);
    assert_eq!(config.format.decimal_places("JPY"), 0);
    assert_eq!(config.format.decimal_places("USD"), 3);
}

#[test]
fn parses_declaration_files() {
    let config =
        resolve("[declaration]\npayees = \"payees.pactole\"\naccounts = \"accounts.pactole\"\n")
            .unwrap();

    assert_eq!(config.declaration.payees.as_deref(), Some("payees.pactole"));
    assert_eq!(
        config.declaration.accounts.as_deref(),
        Some("accounts.pactole")
    );
    assert_eq!(config.declaration.commodities, None);
}

#[test]
fn parses_every_section() {
    let config = resolve(
        "[validation]\npayee = \"warn\"\nunused = \"off\"\n\n\
         [format]\nposting_width = 72\n\n\
         [import]\nbank_account = \"Assets:Checking\"\ncurrency = \"EUR\"\n\
         default_counter_account = \"Expenses:To-Be-Classified\"\n",
    )
    .unwrap();

    assert_eq!(config.validation.payee, ValidationLevel::Warning);
    assert_eq!(config.validation.unused, ValidationLevel::Off);
    assert_eq!(config.format.posting_width, 72);

    let import = config.import.unwrap();
    assert_eq!(import.bank_account, "Assets:Checking");
    assert_eq!(import.currency.as_deref(), Some("EUR"));
    assert_eq!(import.default_counter_account, "Expenses:To-Be-Classified");
    assert!(import.accounts.is_empty());
    assert!(import.rules.is_empty());
}

#[test]
fn parses_report_classification_roots() {
    let config = resolve(
        "[reports]\n\
         assets = [\"Actifs\"]\n\
         liabilities = [\"Passif\", \"Dettes\"]\n\
         equity = [\"Capitaux\"]\n\
         income = [\"Revenus\"]\n\
         expenses = [\"Depenses\", \"Impots\"]\n",
    )
    .unwrap();

    assert_eq!(
        config.reports.assets.as_deref(),
        Some(&["Actifs".to_string()][..])
    );
    assert_eq!(
        config.reports.liabilities.as_deref(),
        Some(&["Passif".to_string(), "Dettes".to_string()][..])
    );
    assert_eq!(
        config.reports.expenses.as_deref(),
        Some(&["Depenses".to_string(), "Impots".to_string()][..])
    );
    assert_eq!(
        config.reports.equity.as_deref(),
        Some(&["Capitaux".to_string()][..])
    );
    assert_eq!(
        config.reports.income.as_deref(),
        Some(&["Revenus".to_string()][..])
    );
}

#[test]
fn parses_uncategorized_expense_accounts() {
    let config = resolve("[reports]\nuncategorized = [\"Depenses:A-Revoir\"]\n").unwrap();

    assert_eq!(
        config.reports.uncategorized.as_deref(),
        Some(&["Depenses:A-Revoir".to_string()][..])
    );
    assert!(config.reports.is_empty());
}

#[test]
fn report_roots_merge_per_key() {
    let global = source("[reports]\nassets = [\"Actifs\"]\nliabilities = [\"Passif\"]\n");
    // The project redefines only `assets`: the global `liabilities` survives.
    let project = source("[reports]\nassets = [\"Biens\"]\n");

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();

    assert_eq!(
        config.reports.assets.as_deref(),
        Some(&["Biens".to_string()][..])
    );
    assert_eq!(
        config.reports.liabilities.as_deref(),
        Some(&["Passif".to_string()][..])
    );
    assert_eq!(config.reports.equity, None);
}

#[test]
fn uncategorized_accounts_merge_per_key() {
    let global = source("[reports]\nuncategorized = [\"Expenses:Review\"]\n");
    let project = source("[reports]\nuncategorized = [\"Expenses:Unsorted\"]\n");

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();

    assert_eq!(
        config.reports.uncategorized.as_deref(),
        Some(&["Expenses:Unsorted".to_string()][..])
    );
}

#[test]
fn parses_import_accounts_and_rules() {
    let config = resolve(
        "[import]\n\
         bank_account = \"Assets:Checking\"\n\
         default_counter_account = \"Expenses:To-Be-Classified\"\n\
         [import.accounts]\n\
         \"000123\" = \"Assets:Checking\"\n\
         \"000456\" = \"Assets:Savings\"\n\
         [[import.rules]]\n\
         payee_contains = \"supermarket\"\n\
         counter_account = \"Expenses:Groceries\"\n\
         payee = \"Supermarket\"\n\
         [[import.rules]]\n\
         direction = \"debit\"\n\
         counter_account = \"Expenses:Other\"\n",
    )
    .unwrap();

    let import = config.import.unwrap();
    assert_eq!(import.accounts["000123"], "Assets:Checking");
    assert_eq!(import.accounts["000456"], "Assets:Savings");
    assert_eq!(import.rules.len(), 2);
    assert_eq!(
        import.rules[0].payee_contains.as_deref(),
        Some("supermarket")
    );
    assert_eq!(
        import.rules[0].counter_account.as_deref(),
        Some("Expenses:Groceries")
    );
    assert_eq!(import.rules[0].payee.as_deref(), Some("Supermarket"));
    assert_eq!(import.rules[1].direction, Some(Direction::Debit));
}

#[test]
fn parses_no_imported_payee_setting() {
    let config = resolve(
        "[import]\n\
         bank_account = \"Assets:Checking\"\n\
         default_counter_account = \"Expenses:Other\"\n\
         no_imported_payee = true\n",
    )
    .unwrap();

    assert!(config.import.unwrap().no_imported_payee);
}

#[test]
fn parses_omit_negative_amount_setting() {
    let config = resolve(
        "[import]\n\
         bank_account = \"Assets:Checking\"\n\
         default_counter_account = \"Expenses:Other\"\n\
         omit_negative_amount = true\n",
    )
    .unwrap();

    assert!(config.import.unwrap().omit_negative_amount);
}

#[test]
fn parses_import_date_field_priorities() {
    let config = resolve(
        "[import]\nbank_account = \"Assets:Bank\"\ndefault_counter_account = \"Expenses:Other\"\ndate_field = [\"user\", \"posted\"]\neffective_date_field = [\"available\", \"user\"]\n",
    )
    .unwrap();

    let import = config.import.unwrap();
    assert_eq!(
        import.date_field,
        vec![ImportDateField::User, ImportDateField::Posted]
    );
    assert_eq!(
        import.effective_date_field,
        Some(vec![ImportDateField::Available, ImportDateField::User])
    );
}

#[test]
fn defaults_import_date_field_to_posted_and_leaves_effective_date_disabled() {
    let config = resolve(
        "[import]\nbank_account = \"Assets:Bank\"\ndefault_counter_account = \"Expenses:Other\"\n",
    )
    .unwrap();

    let import = config.import.unwrap();
    assert_eq!(import.date_field, vec![ImportDateField::Posted]);
    assert_eq!(import.effective_date_field, None);
}

#[test]
fn overrides_beat_project_which_beats_global() {
    let global = source("[validation]\npayee = \"error\"\n[format]\nposting_width = 60\n");
    let project = source("[validation]\npayee = \"warn\"\n");

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();
    assert_eq!(config.validation.payee, ValidationLevel::Warning);
    assert_eq!(config.format.posting_width, 60);

    let config = Config::resolve(
        &[global, project],
        &Overrides {
            payee: Some(ValidationLevel::Error),
            unused: None,
            config: None,
            ..Overrides::default()
        },
    )
    .unwrap();
    assert_eq!(config.validation.payee, ValidationLevel::Error);
}

#[test]
fn validation_keys_merge_per_key_and_overrides_win() {
    let global = source("[validation]\npayee = \"error\"\nunused = \"error\"\n");
    // The project redefines only `unused`: the global `payee` survives.
    let project = source("[validation]\nunused = \"off\"\n");

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();
    assert_eq!(config.validation.payee, ValidationLevel::Error);
    assert_eq!(config.validation.unused, ValidationLevel::Off);

    // Overrides beat both layers, one key at a time.
    let config = Config::resolve(
        &[global, project],
        &Overrides {
            payee: Some(ValidationLevel::Warning),
            unused: Some(ValidationLevel::Error),
            config: None,
            ..Overrides::default()
        },
    )
    .unwrap();
    assert_eq!(config.validation.payee, ValidationLevel::Warning);
    assert_eq!(config.validation.unused, ValidationLevel::Error);
}

#[test]
fn a_higher_precedence_unused_group_replaces_inherited_individual_levels() {
    let global = source("[validation]\naccount-unused = \"warn\"\ncommodity-unused = \"error\"\n");
    let project = source("[validation]\nunused = \"off\"\n");

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();

    assert_eq!(config.validation.unused, ValidationLevel::Off);
    assert_eq!(config.validation.account_unused, None);
    assert_eq!(config.validation.commodity_unused, None);
}

#[test]
fn an_individual_level_in_the_same_layer_overrides_its_group() {
    let global = source("[validation]\naccount-unused = \"warn\"\n");
    let project = source("[validation]\nunused = \"off\"\naccount-unused = \"error\"\n");

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();

    assert_eq!(config.validation.unused, ValidationLevel::Off);
    assert_eq!(
        config.validation.account_unused,
        Some(ValidationLevel::Error)
    );
}

#[test]
fn import_tables_merge_per_key_and_rules_in_block() {
    let global = source(
        "[import]\n\
         bank_account = \"Assets:Checking\"\n\
         currency = \"EUR\"\n\
         default_counter_account = \"Expenses:To-Be-Classified\"\n\
         [import.accounts]\n\
         \"000123\" = \"Assets:Checking\"\n\
         \"000456\" = \"Assets:Savings\"\n\
         [[import.rules]]\n\
         payee_contains = \"global\"\n\
         counter_account = \"Expenses:Global\"\n",
    );
    let project = source(
        "[import]\n\
         default_counter_account = \"Expenses:Uncategorized\"\n\
         [import.accounts]\n\
         \"000456\" = \"Assets:Joint\"\n\
         \"000789\" = \"Assets:Card\"\n\
         [[import.rules]]\n\
         payee_contains = \"project\"\n\
         counter_account = \"Expenses:Project\"\n",
    );

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();
    let import = config.import.unwrap();

    // Per-key merge: untouched keys survive, overridden keys win.
    assert_eq!(import.bank_account, "Assets:Checking");
    assert_eq!(import.currency.as_deref(), Some("EUR"));
    assert_eq!(import.default_counter_account, "Expenses:Uncategorized");
    assert_eq!(import.accounts.len(), 3);
    assert_eq!(import.accounts["000456"], "Assets:Joint");

    // Rules are replaced in block, never concatenated.
    assert_eq!(import.rules.len(), 1);
    assert_eq!(import.rules[0].payee_contains.as_deref(), Some("project"));
}

#[test]
fn accepts_the_off_validation_level() {
    let config = resolve("[validation]\npayee = \"off\"\n").unwrap();

    assert_eq!(config.validation.payee, ValidationLevel::Off);
}

#[test]
fn rejects_an_unknown_validation_level() {
    let error = resolve("[validation]\npayee = \"strict\"\n").unwrap_err();

    assert!(
        matches!(&error, ConfigError::Invalid { message, .. }
            if message.contains("`strict`") && message.contains("`off`, `warn` or `error`")),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_an_unknown_unused_validation_level() {
    let error = resolve("[validation]\nunused = \"strict\"\n").unwrap_err();

    assert!(
        matches!(&error, ConfigError::Invalid { message, .. }
            if message.contains("`strict`") && message.contains("`off`, `warn` or `error`")),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_a_zero_posting_width() {
    let error = resolve("[format]\nposting_width = 0\n").unwrap_err();

    assert!(
        matches!(&error, ConfigError::Invalid { message, .. }
            if message.contains("posting_width")),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_an_incomplete_import_section() {
    let error = resolve("[import]\nbank_account = \"Assets:Checking\"\n").unwrap_err();

    assert!(
        matches!(&error, ConfigError::Invalid { message, .. }
            if message.contains("default_counter_account")),
        "unexpected error: {error}"
    );
}

#[test]
fn rejects_unknown_keys_in_every_section() {
    for contents in [
        "[validation]\npaye = \"warn\"\n",
        "[validation]\nusued = \"warn\"\n",
        "[declaration]\npayes = \"payees.pactole\"\n",
        "[format]\nposting_widthh = 40\n",
        "[reports]\nassets_roots = [\"Assets\"]\n",
        "[import]\nbankaccount = \"Assets:Checking\"\n",
        "[unknown]\nkey = 1\n",
    ] {
        assert!(
            matches!(resolve(contents), Err(ConfigError::Parse { .. })),
            "expected a parse error for {contents:?}"
        );
    }
}

#[test]
fn an_invalid_value_names_the_layer_that_defines_it() {
    let global = Source {
        path: Path::new("global.toml"),
        contents: "[validation]\npayee = \"strict\"\n",
    };
    let project = Source {
        path: Path::new("project.toml"),
        contents: "[validation]\npayee = \"warn\"\n",
    };

    let error = Config::resolve(&[global, project], &Overrides::default()).unwrap_err();

    assert!(
        matches!(&error, ConfigError::Invalid { path, .. } if path == Path::new("global.toml")),
        "unexpected error: {error}"
    );
}

#[test]
fn an_incomplete_import_section_names_the_layer_that_defines_it() {
    let global = Source {
        path: Path::new("global.toml"),
        contents: "[validation]\npayee = \"warn\"\n",
    };
    let project = Source {
        path: Path::new("project.toml"),
        contents: "[import]\nbank_account = \"Assets:Checking\"\n",
    };

    let error = Config::resolve(&[global, project], &Overrides::default()).unwrap_err();

    assert!(
        matches!(&error, ConfigError::Invalid { path, .. } if path == Path::new("project.toml")),
        "unexpected error: {error}"
    );
}

#[test]
fn load_uses_an_explicit_file_as_the_only_layer() {
    let dir = std::env::temp_dir().join(format!(
        "pactole-config-test-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir).unwrap();

    let explicit = dir.join("custom.toml");
    std::fs::write(&explicit, "[validation]\npayee = \"warn\"\n").unwrap();

    // The project layer is ignored when an explicit file is given.
    let project = dir.join("pactole.toml");
    std::fs::write(&project, "[validation]\npayee = \"error\"\n").unwrap();

    let config = Config::load(Some(&explicit), Some(&project), &Overrides::default()).unwrap();
    assert_eq!(config.validation.payee, ValidationLevel::Warning);

    // An explicit file that does not exist is an error.
    let missing = dir.join("missing.toml");
    let error = Config::load(Some(&missing), None, &Overrides::default()).unwrap_err();
    assert!(
        matches!(error, ConfigError::Read { .. }),
        "unexpected: {error}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn load_skips_an_absent_project_layer() {
    let missing = PathBuf::from("/nonexistent/pactole/pactole.toml");

    // A nonexistent project file is skipped silently (no error). The
    // assertion is deliberately independent of whatever global layer the
    // environment may provide.
    let _config = Config::load(None, Some(&missing), &Overrides::default()).unwrap();
}

#[test]
fn the_config_validation_level_defaults_to_warn_and_can_be_overridden() {
    let config = resolve("").unwrap();
    assert_eq!(config.validation.config, ValidationLevel::Warning);

    let config = resolve("[validation]\nconfig = \"error\"\n").unwrap();
    assert_eq!(config.validation.config, ValidationLevel::Error);

    let config = Config::resolve(
        &[source("[validation]\nconfig = \"error\"\n")],
        &Overrides {
            config: Some(ValidationLevel::Off),
            ..Overrides::default()
        },
    )
    .unwrap();
    assert_eq!(config.validation.config, ValidationLevel::Off);

    let error = resolve("[validation]\nconfig = \"loud\"\n").unwrap_err();
    assert!(
        matches!(error, ConfigError::Invalid { .. }),
        "unexpected: {error}"
    );
}

#[test]
fn references_record_names_key_paths_and_their_origins() {
    use pactole_config::ConfigReferenceKind;

    let global = Source {
        path: Path::new("global.toml"),
        contents: "[reports]\nassets = [\"Assets\"]\n",
    };
    let project = Source {
        path: Path::new("project.toml"),
        contents: "[import]\n\
                   bank_account = \"Assets:Checking\"\n\
                   currency = \"EUR\"\n\
                   default_counter_account = \"Expenses:ToReview\"\n\
                   \n\
                   [import.accounts]\n\
                   \"123\" = \"Assets:Savings\"\n\
                   \n\
                   [[import.rules]]\n\
                   counter_account = \"Expenses:Food\"\n\
                   payee = \"Employer\"\n",
    };

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();
    let references = config.references();

    let find = |path: &str| {
        references
            .iter()
            .find(|reference| reference.key_path.to_string() == path)
            .unwrap_or_else(|| panic!("no reference at `{path}`: {references:?}"))
    };

    let bank = find("import.bank_account");
    assert_eq!(bank.kind, ConfigReferenceKind::Account);
    assert_eq!(bank.name, "Assets:Checking");
    assert_eq!(bank.origin, Path::new("project.toml"));

    let currency = find("import.currency");
    assert_eq!(currency.kind, ConfigReferenceKind::Commodity);
    assert_eq!(currency.name, "EUR");

    let mapping = find("import.accounts.123");
    assert_eq!(mapping.kind, ConfigReferenceKind::Account);
    assert_eq!(mapping.name, "Assets:Savings");

    let rule_payee = find("import.rules[0].payee");
    assert_eq!(rule_payee.kind, ConfigReferenceKind::Payee);
    assert_eq!(rule_payee.name, "Employer");

    // A lower layer keeps the origin of the list it supplied.
    let asset_root = find("reports.assets[0]");
    assert_eq!(asset_root.kind, ConfigReferenceKind::AccountRoot);
    assert_eq!(asset_root.origin, Path::new("global.toml"));
}

#[test]
fn report_currency_merges_and_is_a_commodity_reference() {
    use pactole_config::ConfigReferenceKind;

    let global = Source {
        path: Path::new("global.toml"),
        contents: "[reports]\ncurrency = \"USD\"\nassets = [\"Actifs\"]\n",
    };
    let project = Source {
        path: Path::new("project.toml"),
        contents: "[reports]\ncurrency = \"EUR\"\n",
    };

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();

    assert_eq!(config.reports.currency.as_deref(), Some("EUR"));
    let references = config.references();
    let currency = references
        .iter()
        .find(|reference| reference.key_path.to_string() == "reports.currency")
        .expect("reports.currency must be a journal reference");
    assert_eq!(currency.kind, ConfigReferenceKind::Commodity);
    assert_eq!(currency.name, "EUR");
    assert_eq!(currency.origin, Path::new("project.toml"));
}

#[test]
fn a_higher_layer_replaces_the_origin_of_a_redefined_list() {
    let global = Source {
        path: Path::new("global.toml"),
        contents: "[reports]\nassets = [\"Assets\"]\n",
    };
    let project = Source {
        path: Path::new("project.toml"),
        contents: "[reports]\nassets = [\"Actifs\"]\n",
    };

    let config = Config::resolve(&[global, project], &Overrides::default()).unwrap();

    let roots: Vec<_> = config
        .references()
        .iter()
        .filter(|reference| reference.key_path.to_string().starts_with("reports.assets"))
        .collect();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].name, "Actifs");
    assert_eq!(roots[0].origin, Path::new("project.toml"));
}
