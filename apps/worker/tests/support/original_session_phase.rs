//! Data-only directory selection; process/guardian validation remains in parent.
use std::path::Path;
pub fn belongs_to_trigger(trigger: &Path, candidate: &str) -> bool {
    let Some(stem) = trigger.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let prefix = format!("{stem}.phase-");
    candidate
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_suffix(".json"))
        .is_some_and(|digits| digits.len() >= 2 && digits.bytes().all(|b| b.is_ascii_digit()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renamed_trigger_selects_its_own_published_phases_only() {
        let current = Path::new("bootstrap-fixture/original-trigger.json");
        assert!(belongs_to_trigger(
            current,
            "original-trigger.phase-03.json"
        ));
        assert!(belongs_to_trigger(
            current,
            "original-trigger.phase-100.json"
        ));
        assert!(!belongs_to_trigger(current, "trigger.phase-03.json"));
        assert!(!belongs_to_trigger(
            Path::new("trigger.json"),
            "original-trigger.phase-03.json"
        ));
        assert!(belongs_to_trigger(
            Path::new("trigger.json"),
            "trigger.phase-03.json"
        ));
    }
    #[test]
    fn partial_markers_and_foreign_paths_are_not_final_phase_frames() {
        for name in [
            "original-trigger.phase-03.json.tmp",
            "original-trigger.phase-.json",
            "original-trigger.phase-x3.json",
            "original-trigger.phase-03.ready",
            "foreign/original-trigger.phase-03.json",
            "original-trigger.result.json",
        ] {
            assert!(
                !belongs_to_trigger(Path::new("original-trigger.json"), name),
                "{name}"
            );
        }
    }
}
