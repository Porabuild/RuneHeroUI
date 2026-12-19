//! The shared `validate` / `validationErrors` model.
//!
//! Pure validation state and resolution logic shared by form controls without
//! any runtime or renderer dependency.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::core::SharedString;

/// How a form or field enforces and reveals validation errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ValidationBehavior {
    /// Commit-gated validation: a failed field blocks submission and reveals
    /// constraint/`validate` failures on commit (blur, toggle, step, submit).
    #[default]
    Native,
    /// React Aria's `aria` behavior: messages are shown live and submission
    /// proceeds without native constraint blocking.
    Allow,
}

static NEXT_RECORD_REVISION: AtomicU64 = AtomicU64::new(1);

fn next_record_revision() -> u64 {
    NEXT_RECORD_REVISION.fetch_add(1, Ordering::Relaxed)
}

/// HeroUI v3's `ValidationErrors` — `Record<string, string | string[]>`, the
/// server-side errors a `Form` routes by field name.
///
/// Identity is carried by [`Self::revision`], not structural equality:
/// clones share a revision, while freshly constructed or mutated records mint a
/// new revision so re-sent identical responses still re-arm fields.
#[derive(Clone, Debug)]
pub struct ValidationErrors {
    revision: u64,
    entries: BTreeMap<SharedString, Vec<SharedString>>,
}

impl ValidationErrors {
    /// A new, empty record representing a fresh server response.
    pub fn new() -> Self {
        Self {
            revision: next_record_revision(),
            entries: BTreeMap::new(),
        }
    }

    /// The record's identity revision.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether no name carries a message.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The messages recorded for `name` — `record[name]`, `None` when absent.
    pub fn get(&self, name: &str) -> Option<&[SharedString]> {
        self.entries.get(name).map(Vec::as_slice)
    }

    /// Iterates `(name, messages)` in deterministic name order.
    pub fn iter(&self) -> impl Iterator<Item = (&SharedString, &[SharedString])> {
        self.entries
            .iter()
            .map(|(name, messages)| (name, &**messages))
    }

    /// The names carrying at least one message, in deterministic name order.
    pub fn names(&self) -> impl Iterator<Item = &SharedString> {
        self.entries.keys()
    }

    /// `record[name] = message` — mints a new revision.
    pub fn set(mut self, name: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        self.entries.insert(name.into(), vec![message.into()]);
        self.revision = next_record_revision();
        self
    }

    /// `record[name] = [m0, m1, ...]` — mints a new revision.
    pub fn set_many(
        mut self,
        name: impl Into<SharedString>,
        messages: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        let messages: Vec<SharedString> = messages.into_iter().map(Into::into).collect();
        self.entries.insert(name.into(), messages);
        self.revision = next_record_revision();
        self
    }
}

impl Default for ValidationErrors {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for ValidationErrors {
    /// Content equality only; [`Self::revision`] is checked explicitly.
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl Eq for ValidationErrors {}

/// `validate` — returns `None` when the value is acceptable, or an error message.
pub type Validator<T> = Arc<dyn Fn(&T) -> Option<SharedString> + 'static>;

/// Resolved validation flag and messages for a field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Validity {
    /// Whether the value is invalid.
    pub is_invalid: bool,
    /// The validation messages, if any.
    pub messages: Vec<SharedString>,
}

impl Validity {
    /// The first message, if any.
    pub fn first(&self) -> Option<SharedString> {
        self.messages.first().cloned()
    }

    /// Every message joined by a single space in upstream order.
    pub fn joined(&self) -> String {
        self.messages
            .iter()
            .map(|message| &message[..])
            .collect::<Vec<&str>>()
            .join(" ")
    }
}

/// Resolves a field's validity from controlled flag, server errors, validator output,
/// and fallback `errorMessage`.
pub fn resolve(
    is_invalid: bool,
    errors: &[SharedString],
    validate_result: Option<SharedString>,
    own_message: Option<SharedString>,
) -> Validity {
    let mut messages: Vec<SharedString> = Vec::new();
    messages.extend(errors.iter().cloned());
    if let Some(m) = validate_result {
        messages.push(m);
    }
    if messages.is_empty() {
        if let Some(m) = own_message {
            messages.push(m);
        }
    }
    Validity {
        is_invalid: is_invalid || !messages.is_empty(),
        messages,
    }
}

/// Commit-gated validity snapshot painted under [`ValidationBehavior::Native`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidationDisplay {
    pending: Validity,
    displayed: Validity,
    commit_queued: bool,
}

impl ValidationDisplay {
    /// Records the current frame's commit-gated validity; applies any queued commit.
    pub fn sync(&mut self, pending: Validity) {
        self.pending = pending;
        if self.commit_queued {
            self.commit_queued = false;
            self.displayed = self.pending.clone();
        }
    }

    /// Queues a commit to land on the next [`Self::sync`].
    pub fn queue_commit(&mut self) {
        self.commit_queued = true;
    }

    /// Commits immediately against the last synced pending snapshot.
    /// Returns `true` if [`Self::displayed`] changed.
    pub fn commit(&mut self) -> bool {
        self.commit_queued = false;
        if self.displayed == self.pending {
            return false;
        }
        self.displayed = self.pending.clone();
        true
    }

    /// Clears displayed validity and cancels any queued commit.
    /// Returns `true` if displayed validity or queue state changed.
    pub fn reset(&mut self) -> bool {
        let was_queued = self.commit_queued;
        self.commit_queued = false;
        if self.displayed == Validity::default() && !was_queued {
            return false;
        }
        self.displayed = Validity::default();
        true
    }

    /// The commit-gated validity as last synced.
    pub fn pending(&self) -> &Validity {
        &self.pending
    }

    /// The displayed snapshot painted under [`ValidationBehavior::Native`].
    pub fn displayed(&self) -> &Validity {
        &self.displayed
    }
}

/// Computes the validity snapshot a field should paint and expose.
pub fn display_validity(
    behavior: ValidationBehavior,
    live: &Validity,
    is_invalid: bool,
    server_errors: &[SharedString],
    displayed: &Validity,
    error_message: Option<SharedString>,
) -> Validity {
    if behavior == ValidationBehavior::Allow {
        return live.clone();
    }
    let mut display = resolve(is_invalid, server_errors, None, None);
    display.messages.extend(displayed.messages.iter().cloned());
    display.is_invalid |= displayed.is_invalid;
    if display.messages.is_empty() && display.is_invalid {
        if let Some(message) = error_message {
            display.messages.push(message);
        }
    }
    display
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> SharedString {
        SharedString::from(v)
    }

    #[test]
    fn clean_value_is_valid() {
        let v = resolve(false, &[], None, None);
        assert!(!v.is_invalid);
        assert!(v.messages.is_empty());
        assert_eq!(v.first(), None);
        assert_eq!(v.joined(), "");
    }

    #[test]
    fn is_invalid_and_sources_follow_priority() {
        let v = resolve(true, &[], None, None);
        assert!(v.is_invalid);
        assert!(v.messages.is_empty());

        let v = resolve(
            false,
            &[s("Already taken"), s("Try another")],
            Some(s("Too short")),
            Some(s("Fallback")),
        );
        assert_eq!(
            v.messages,
            vec![s("Already taken"), s("Try another"), s("Too short")]
        );
        assert_eq!(v.first(), Some(s("Already taken")));
        assert_eq!(v.joined(), "Already taken Try another Too short");

        let fallback = resolve(false, &[], None, Some(s("Fallback")));
        assert!(fallback.is_invalid);
        assert_eq!(fallback.messages, vec![s("Fallback")]);
    }

    #[test]
    fn validation_errors_map_and_mint_revisions() {
        let record = ValidationErrors::new()
            .set("email", "Already registered")
            .set_many("roles", ["Role A", "Role B"]);
        assert_eq!(record.get("email"), Some(&[s("Already registered")][..]));
        assert_eq!(record.get("roles"), Some(&[s("Role A"), s("Role B")][..]));
        assert_eq!(record.get("absent"), None);
        assert_eq!(
            record.names().cloned().collect::<Vec<_>>(),
            vec![s("email"), s("roles")]
        );
        assert_eq!(record.iter().count(), 2);

        let clone = record.clone();
        assert_eq!(clone.revision(), record.revision());
        assert_eq!(clone, record);

        let rebuilt = ValidationErrors::default()
            .set("email", "Already registered")
            .set_many("roles", ["Role A", "Role B"]);
        assert_eq!(rebuilt, record);
        assert_ne!(rebuilt.revision(), record.revision());
        assert_ne!(rebuilt.revision(), 0);
    }

    #[test]
    fn validation_display_gates_commits_and_resets() {
        let bad = Validity {
            is_invalid: true,
            messages: vec![s("bad")],
        };
        let mut display = ValidationDisplay::default();
        display.sync(bad.clone());
        assert_eq!(display.displayed(), &Validity::default());
        assert_eq!(display.pending(), &bad);

        display.queue_commit();
        assert_eq!(display.displayed(), &Validity::default());
        display.sync(bad.clone());
        assert_eq!(display.displayed(), &bad);

        assert!(!display.commit());
        assert!(display.reset());
        assert_eq!(display.displayed(), &Validity::default());
        assert!(!display.reset());

        display.queue_commit();
        assert!(display.reset());
        display.sync(bad.clone());
        assert_eq!(display.displayed(), &Validity::default());
        assert!(display.commit());
        assert_eq!(display.displayed(), &bad);
    }

    #[test]
    fn display_validity_respects_behavior() {
        let live = resolve(false, &[], Some(s("Too short")), None);
        let empty = Validity::default();
        assert_eq!(
            display_validity(ValidationBehavior::Allow, &live, false, &[], &empty, None),
            live
        );
        assert_eq!(
            display_validity(ValidationBehavior::Native, &live, false, &[], &empty, None),
            empty
        );
        let forced = display_validity(
            ValidationBehavior::Native,
            &live,
            true,
            &[],
            &empty,
            Some(s("Invalid value")),
        );
        assert!(forced.is_invalid);
        assert_eq!(forced.messages, vec![s("Invalid value")]);
    }
}
