//! Shared `selectionMode` and `selectionBehavior` semantics.
//!
//! Pure functions used by toggle groups, dropdown menus, tables, and pickers so
//! every selectable collection agrees on activation rules.

use crate::core::{SelectionBehavior, SelectionMode, SharedString};

/// Pinned React Aria's en-US list conjunction, preserving the caller's key order.
pub fn format_selected_names(names: &[SharedString]) -> String {
    let mut text = String::new();
    for (i, name) in names.iter().enumerate() {
        if i > 0 {
            text.push_str(match (names.len(), i + 1 == names.len()) {
                (2, _) => " and ",
                (_, true) => ", and ",
                _ => ", ",
            });
        }
        text.push_str(name);
    }
    text
}

/// What an unmodified Escape press does in a selectable collection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EscapeKeyBehavior {
    /// Clear a nonempty selection and consume the key.
    #[default]
    ClearSelection,
    /// Leave selection unchanged and let the key bubble.
    None,
}

/// Whether activating an item in `mode` has a selection change to report.
pub fn reports_changes(mode: SelectionMode) -> bool {
    mode != SelectionMode::None
}

/// Normalizes a keyed selection to JS `Set` insertion semantics: duplicates
/// collapse to their first insertion, and single mode retains at most one key.
pub fn normalize_selection(keys: Vec<SharedString>, multiple: bool) -> Vec<SharedString> {
    let mut out: Vec<SharedString> = Vec::with_capacity(keys.len());
    for key in keys {
        if out.contains(&key) {
            continue;
        }
        out.push(key);
        if !multiple {
            break;
        }
    }
    out
}

/// Toggles `key` in an ordered selection: removal deletes in place and
/// insertion appends.
pub fn toggle_key(selection: &mut Vec<SharedString>, key: &SharedString) {
    if let Some(at) = selection.iter().position(|k| k == key) {
        selection.remove(at);
    } else {
        selection.push(key.clone());
    }
}

/// The selection after activating `key`.
///
/// `Single` collapses to just `key` (or clears it, unless `disallow_empty`);
/// `Multiple` toggles membership; `None` is inert.
pub fn next_selection(
    current: &[SharedString],
    key: &SharedString,
    mode: SelectionMode,
    disallow_empty: bool,
) -> Vec<SharedString> {
    let is_selected = current.iter().any(|k| k == key);
    match mode {
        SelectionMode::None => current.to_vec(),
        SelectionMode::Single => {
            if is_selected && !disallow_empty {
                Vec::new()
            } else {
                vec![key.clone()]
            }
        }
        SelectionMode::Multiple => {
            if is_selected {
                if disallow_empty && current.len() == 1 {
                    return current.to_vec();
                }
                current.iter().filter(|k| *k != key).cloned().collect()
            } else {
                let mut next = current.to_vec();
                next.push(key.clone());
                next
            }
        }
    }
}

/// The selection after an activation with React Stately's `selectionBehavior` applied.
pub fn next_selection_with_behavior(
    current: &[SharedString],
    key: &SharedString,
    mode: SelectionMode,
    behavior: SelectionBehavior,
    disallow_empty: bool,
) -> Vec<SharedString> {
    match (mode, behavior) {
        (SelectionMode::Multiple, SelectionBehavior::Replace) => vec![key.clone()],
        _ => next_selection(current, key, mode, disallow_empty),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(items: &[&str]) -> Vec<SharedString> {
        items.iter().map(|s| SharedString::from(*s)).collect()
    }

    #[test]
    fn formats_selected_names_with_en_us_conjunction() {
        assert_eq!(format_selected_names(&[]), "");
        assert_eq!(format_selected_names(&keys(&["One"])), "One");
        assert_eq!(format_selected_names(&keys(&["One", "Two"])), "One and Two");
        assert_eq!(
            format_selected_names(&keys(&["One", "Two", "Three"])),
            "One, Two, and Three"
        );
    }

    #[test]
    fn normalize_and_toggle_preserve_insertion_order() {
        assert_eq!(
            normalize_selection(keys(&["b", "a", "b", "c"]), true),
            keys(&["b", "a", "c"])
        );
        assert_eq!(normalize_selection(keys(&["a", "b"]), false), keys(&["a"]));
        let mut selection = keys(&["a", "b", "c"]);
        toggle_key(&mut selection, &SharedString::from("b"));
        assert_eq!(selection, keys(&["a", "c"]));
        toggle_key(&mut selection, &SharedString::from("d"));
        assert_eq!(selection, keys(&["a", "c", "d"]));
    }

    #[test]
    fn mode_and_behavior_rules_hold() {
        assert!(!reports_changes(SelectionMode::None));
        assert!(reports_changes(SelectionMode::Single));
        assert!(reports_changes(SelectionMode::Multiple));
        assert_eq!(
            EscapeKeyBehavior::default(),
            EscapeKeyBehavior::ClearSelection
        );

        assert_eq!(
            next_selection(
                &keys(&["a"]),
                &SharedString::from("b"),
                SelectionMode::None,
                false
            ),
            keys(&["a"])
        );
        assert_eq!(
            next_selection(
                &keys(&["a"]),
                &SharedString::from("b"),
                SelectionMode::Single,
                false
            ),
            keys(&["b"])
        );
        assert!(
            next_selection(
                &keys(&["a"]),
                &SharedString::from("a"),
                SelectionMode::Single,
                false
            )
            .is_empty()
        );
        assert_eq!(
            next_selection(
                &keys(&["a"]),
                &SharedString::from("a"),
                SelectionMode::Single,
                true
            ),
            keys(&["a"])
        );
        assert_eq!(
            next_selection(
                &keys(&["a"]),
                &SharedString::from("b"),
                SelectionMode::Multiple,
                false
            ),
            keys(&["a", "b"])
        );
        assert_eq!(
            next_selection(
                &keys(&["a"]),
                &SharedString::from("a"),
                SelectionMode::Multiple,
                true
            ),
            keys(&["a"])
        );
        assert_eq!(
            next_selection_with_behavior(
                &keys(&["a", "b"]),
                &SharedString::from("c"),
                SelectionMode::Multiple,
                SelectionBehavior::Replace,
                false
            ),
            keys(&["c"])
        );
        assert_eq!(
            next_selection_with_behavior(
                &keys(&["a", "b"]),
                &SharedString::from("b"),
                SelectionMode::Multiple,
                SelectionBehavior::Replace,
                false
            ),
            keys(&["b"])
        );
    }

    #[test]
    fn exhaustive_invariants_on_small_key_sets() {
        let alphabet = ["a", "b", "c"];
        let subsets = [
            vec![],
            keys(&["a"]),
            keys(&["b"]),
            keys(&["a", "b"]),
            keys(&["b", "a", "c"]),
        ];
        for sel in &subsets {
            for k_str in alphabet {
                let k = SharedString::from(k_str);
                let mut twice = sel.clone();
                toggle_key(&mut twice, &k);
                toggle_key(&mut twice, &k);
                let mut s1 = sel.clone();
                let mut s2 = twice;
                s1.sort();
                s2.sort();
                assert_eq!(s1, s2);

                for disallow in [false, true] {
                    let single = next_selection(sel, &k, SelectionMode::Single, disallow);
                    assert!(single.len() <= 1);
                    let multi = next_selection(sel, &k, SelectionMode::Multiple, disallow);
                    if disallow && !sel.is_empty() {
                        assert!(!multi.is_empty());
                    }
                    let none = next_selection(sel, &k, SelectionMode::None, disallow);
                    assert_eq!(&none, sel);
                }
            }
        }
    }
}
