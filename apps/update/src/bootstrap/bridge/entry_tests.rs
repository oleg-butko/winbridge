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

fn reentry_input(f: &Fixture) -> (PathBuf, UpdaterBridgeReentryBootstrap, String) {
    let mut prepared = f.prepare();
    let ticket = prepared
        .write_bootstrap(&f.keeper, None, 1000, || Ok(()))
        .unwrap();
    let original = prepared.input.as_ref().unwrap().clone();
    let path = prepared.helper.join("bootstrap.json");
    drop(prepared);
    let wrapper = UpdaterBridgeReentryBootstrap {
        reentry_version: KEEPER_BRIDGE_REENTRY_CONTRACT,
        original,
        previous: KeeperBridgeClosingBinding {
            session_id: uuid::Uuid::new_v4().to_string(),
            launch_id: uuid::Uuid::new_v4().to_string(),
            ticket_sha256: "a".repeat(64),
            envelope_sha256: "b".repeat(64),
            abort_request_id: uuid::Uuid::new_v4().to_string(),
        },
        previous_report_sha256: "c".repeat(64),
    };
    validate_bridge_reentry_bootstrap(&wrapper).unwrap();
    fs::write(&path, serde_json::to_vec(&wrapper).unwrap()).unwrap();
    (path, wrapper, ticket.token)
}
#[test]
fn bridge_entry_v2_uses_distinct_wrapper_and_same_read_pins_without_initial_constructor_or_sql() {
    use crate::bootstrap::bridge_entry::input::Entry;
    let f = Fixture::new();
    let (path, wrapper, token) = reentry_input(&f);
    assert!(Input::load(
        &f.runtime.join("winbridge-update.local.json"),
        &f.session,
        &f.launch,
        &token
    )
    .is_err());
    let entry = Entry::load(
        &f.runtime.join("winbridge-update.local.json"),
        &f.session,
        &f.launch,
        &token,
    )
    .unwrap();
    let Entry::Reentry(input) = entry else {
        panic!("V2 input must never select initial V1 constructor")
    };
    assert_eq!(input.envelope(), &wrapper);
    assert_eq!(
        input.input_sha256(),
        &crate::sha256(&fs::read(path).unwrap())
    );
    input.require_unchanged().unwrap();
    f.unchanged();
}
#[test]
fn bridge_entry_v2_refuses_mixed_duplicate_missing_versions_and_changed_scope_before_sql() {
    use crate::bootstrap::bridge_entry::input::Entry;
    for fault in 0..12 {
        let f = Fixture::new();
        let (path, mut wrapper, mut token) = reentry_input(&f);
        let mut value = serde_json::to_value(&wrapper).unwrap();
        let mut launch = f.launch.clone();
        match fault {
            0 => {
                let raw = fs::read_to_string(&path).unwrap();
                let bad = raw.replace(
                    "\"reentryVersion\":2",
                    "\"reentryVersion\":2,\"reentryVersion\":2",
                );
                assert_ne!(bad, raw);
                fs::write(&path, bad).unwrap();
            }
            1 => {
                let raw = fs::read_to_string(&path).unwrap();
                let bad = raw.replace(
                    "\"contractVersion\":1",
                    "\"contractVersion\":1,\"contractVersion\":1",
                );
                assert_ne!(bad, raw);
                fs::write(&path, bad).unwrap();
            }
            2 => {
                value["contractVersion"] = 1.into();
                fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
            3 => {
                value.as_object_mut().unwrap().remove("reentryVersion");
                fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
            4 => {
                value["reentryVersion"] = 1.into();
                fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
            5 => token = "0".repeat(64),
            6 => launch = uuid::Uuid::new_v4().to_string(),
            7 => {
                wrapper.original.updater_journal_schema += 1;
                fs::write(&path, serde_json::to_vec(&wrapper).unwrap()).unwrap();
            }
            8 => {
                wrapper.original.updater_config.sha256 = "0".repeat(64);
                fs::write(&path, serde_json::to_vec(&wrapper).unwrap()).unwrap();
            }
            9 => fs::hard_link(&path, path.with_file_name("alias.json")).unwrap(),
            10 => fs::write(&path, vec![b'x'; 65537]).unwrap(),
            _ => {
                value["reentryVersion"] = true.into();
                fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
        }
        assert!(
            Entry::load(
                &f.runtime.join("winbridge-update.local.json"),
                &f.session,
                &launch,
                &token
            )
            .is_err(),
            "fault {fault}"
        );
        f.unchanged();
    }
}
