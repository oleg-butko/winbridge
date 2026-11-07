//! Read pins/data only, with synthetic build/process metadata and cold input.
//! These checks grant no creator, worker, migration or live entry authority.
use super::*;
use crate::bootstrap::bridge_entry::Input;

#[test]
fn bridge_entry_reads_only_the_fixed_pinned_input_and_never_opens_the_sqlite_sentinel() {
    let f = Fixture::new();
    let mut prepared = f.prepare();
    let ticket = prepared
        .write_bootstrap(&f.keeper, None, 1000, || Ok(()))
        .unwrap();
    let envelope = prepared.input.as_ref().unwrap().clone();
    drop(prepared);
    let input = Input::load(
        &f.runtime.join("winbridge-update.local.json"),
        &f.session,
        &f.launch,
        &ticket.token,
    )
    .unwrap();
    assert_eq!(input.envelope(), &envelope);
    assert_eq!(input.input_sha256(), ticket.envelope.sha256);
    input.require_unchanged().unwrap();
    f.unchanged();
}

#[test]
fn bridge_entry_refuses_foreign_cli_token_aliases_duplicate_fields_limits_and_hardlinks_before_sql()
{
    for fault in 0..10 {
        let f = Fixture::new();
        let mut prepared = f.prepare();
        let ticket = prepared
            .write_bootstrap(&f.keeper, None, 1000, || Ok(()))
            .unwrap();
        let path = prepared.helper.join("bootstrap.json");
        let mut envelope = prepared.input.as_ref().unwrap().clone();
        drop(prepared);
        let mut config = f.runtime.join("winbridge-update.local.json");
        let mut session = f.session.clone();
        let mut launch = f.launch.clone();
        let mut token = ticket.token;
        match fault {
            0 => launch = uuid::Uuid::new_v4().to_string(),
            1 => token = "0".repeat(64),
            2 => session = uuid::Uuid::new_v4().to_string(),
            3 => {
                let mut value = serde_json::to_value(&envelope).unwrap();
                value["root"] = serde_json::json!({"future":"rows"});
                fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
            4 => fs::write(&path, vec![b'x'; 65537]).unwrap(),
            5 => {
                let raw = fs::read_to_string(&path).unwrap();
                let duplicate = raw.replace(
                    "\"contractVersion\":1",
                    "\"contractVersion\":1,\"contractVersion\":1",
                );
                assert_ne!(raw, duplicate);
                fs::write(&path, duplicate).unwrap();
            }
            6 => fs::hard_link(&path, path.with_file_name("alias.json")).unwrap(),
            7 => {
                let alias = f.runtime.join("alias-config.json");
                fs::copy(&config, &alias).unwrap();
                config = alias;
            }
            8 => {
                envelope.updater_journal_schema += 1;
                fs::write(&path, serde_json::to_vec(&envelope).unwrap()).unwrap();
            }
            _ => fs::write(&path, b"").unwrap(),
        }
        assert!(
            Input::load(&config, &session, &launch, &token).is_err(),
            "fault {fault}"
        );
        f.unchanged();
    }
}

#[test]
fn bridge_entry_invalid_ids_and_tokens_fail_before_reading_even_a_missing_config() {
    let f = Fixture::new();
    let missing = f.runtime.join("must-not-be-read.json");
    for (session, launch, token) in [
        ("../escape".into(), f.launch.clone(), "a".repeat(64)),
        (f.session.clone(), f.session.clone(), "a".repeat(64)),
        (
            f.session.clone(),
            f.launch.clone(),
            "RAW-SECRET-MUST-NOT-APPEAR".into(),
        ),
    ] {
        let error = Input::load(&missing, &session, &launch, &token)
            .err()
            .unwrap();
        assert!(error.contains("Invalid internal bridge identities/token"));
        assert!(!error.contains("must-not-be-read") && !error.contains(&token));
    }
    assert!(!f.runtime.join("update-bridge").exists());
    f.unchanged();
}
