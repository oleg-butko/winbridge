// Exercise the production loop with real SQLite transitions and synthetic file receipts.
use super::{
    drive, ledger, seed, stages, write, Connection, ReplacementSteps,
    RuntimeReplacementRecord as Record,
};
type Result<T> = std::result::Result<T, String>;

struct Fixture {
    db: Connection,
    expected: Vec<Record>,
    calls: Vec<(&'static str, usize)>,
    fail: Option<(&'static str, usize)>,
}

impl Fixture {
    fn new() -> (Self, Record) {
        let db = Connection::open_in_memory().unwrap();
        let initial = seed(&db);
        let expected = stages(&initial);
        (
            Self {
                db,
                expected,
                calls: Vec::new(),
                fail: None,
            },
            initial,
        )
    }

    fn call(&mut self, op: &'static str, r: &Record) -> Result<()> {
        let event = (op, r.revision as usize);
        self.calls.push(event);
        if self.fail == Some(event) {
            return Err("injected failure".into());
        }
        Ok(())
    }
}

impl ReplacementSteps for Fixture {
    fn create_directory(&mut self, r: &Record) -> Result<Record> {
        self.call("directory", r)?;
        Ok(self.expected[r.revision as usize].clone())
    }
    fn move_file(&mut self, r: &Record) -> Result<Record> {
        self.call("move", r)?;
        Ok(self.expected[r.revision as usize].clone())
    }
    fn persist(&mut self, r: &Record, next: Record) -> Result<Record> {
        self.call("write", r)?;
        assert_eq!(next, self.expected[r.revision as usize]);
        write(&mut self.db, r, &next).map_err(|e| e.to_string())?;
        Ok(next)
    }
    fn finish(&mut self, r: &Record) -> Result<()> {
        self.call("finish", r)
    }
}

fn sequence() -> Vec<(&'static str, usize)> {
    let mut calls = vec![("write", 0), ("directory", 1), ("write", 1)];
    for i in (2..22).step_by(2) {
        calls.extend([("write", i), ("move", i + 1), ("write", i + 1)]);
    }
    calls.push(("finish", 22));
    calls
}

#[test]
fn driver_persists_each_issue_before_effect_and_finishes_once() {
    let (mut f, r) = Fixture::new();
    drive(r.clone(), &mut f).unwrap();
    assert_eq!(f.calls, sequence());
    assert_eq!(
        &ledger(&f.db, &r.intent).unwrap(),
        f.expected.last().unwrap()
    );
}

#[test]
fn driver_stops_at_failure_and_keeps_last_saved_prefix() {
    let calls = sequence();
    for fail in [
        ("write", 0),
        ("directory", 1),
        ("move", 3),
        ("write", 3),
        ("move", 5),
        ("write", 21),
        ("finish", 22),
    ] {
        let (mut f, r) = Fixture::new();
        if fail.0 == "write" {
            // Fail after the current row changed, before its history row is saved.
            f.db.execute_batch(&format!(
                "CREATE TRIGGER deny_receipt BEFORE INSERT ON runtime_replacement_history
                 WHEN NEW.revision = {} BEGIN SELECT RAISE(ABORT, 'injected history failure'); END;",
                fail.1 + 1
            )).unwrap();
            let error = drive(r.clone(), &mut f).unwrap_err();
            assert!(error.contains("injected history failure"), "{error}");
        } else {
            f.fail = Some(fail);
            assert_eq!(drive(r.clone(), &mut f).unwrap_err(), "injected failure");
        }
        let index = calls.iter().position(|c| *c == fail).unwrap();
        assert_eq!(f.calls, calls[..=index]);
        let saved = ledger(&f.db, &r.intent).unwrap();
        let expected = if fail.1 == 0 {
            &r
        } else {
            &f.expected[fail.1 - 1]
        };
        assert_eq!(&saved, expected);
    }
}

#[test]
fn driver_never_dispatches_from_indeterminate() {
    let (mut f, r) = Fixture::new();
    let stopped = r.indeterminate("unknown outcome".into()).unwrap();
    assert!(drive(stopped, &mut f).is_err());
    assert!(f.calls.is_empty());
}
