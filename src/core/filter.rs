//! `useFilter` — ECMA-402 sensitivity-aware string matchers for Autocomplete
//! and ComboBox.

/// `sensitivity` — which differences make two strings distinct.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Sensitivity {
    /// Only base letters differ: `a`, `A` and `á` all match. HeroUI v3's default.
    #[default]
    Base,
    /// Accents count, case does not: `a` matches `A` but not `á`.
    Accent,
    /// Case counts, accents do not: `a` matches `á` but not `A`.
    Case,
    /// Everything counts.
    Variant,
}

impl Sensitivity {
    /// Every sensitivity, in declaration order.
    pub const ALL: [Sensitivity; 4] = [
        Sensitivity::Base,
        Sensitivity::Accent,
        Sensitivity::Case,
        Sensitivity::Variant,
    ];

    /// A human-readable label for this sensitivity.
    pub fn label(self) -> &'static str {
        match self {
            Sensitivity::Base => "base",
            Sensitivity::Accent => "accent",
            Sensitivity::Case => "case",
            Sensitivity::Variant => "variant",
        }
    }

    fn ignores_case(self) -> bool {
        matches!(self, Sensitivity::Base | Sensitivity::Accent)
    }

    fn ignores_accents(self) -> bool {
        matches!(self, Sensitivity::Base | Sensitivity::Case)
    }
}

/// The `useFilter` hook's return value: `contains`, `starts_with`, `ends_with`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Filter {
    sensitivity: Sensitivity,
}

impl Filter {
    /// Creates a filter with the given sensitivity.
    pub fn new(sensitivity: Sensitivity) -> Self {
        Self { sensitivity }
    }

    /// `contains` — whether `text` holds `substring` anywhere.
    pub fn contains(&self, text: &str, substring: &str) -> bool {
        self.fold(text).contains(&self.fold(substring))
    }

    /// Folds `query` once, to check many texts against it with [`FilterQuery::matches`].
    #[cfg(any(feature = "components", test))]
    pub(crate) fn query(&self, query: &str) -> FilterQuery {
        FilterQuery {
            filter: *self,
            needle: (!query.trim().is_empty()).then(|| self.fold(query)),
        }
    }

    /// `startsWith` — whether `text` begins with `prefix`.
    pub fn starts_with(&self, text: &str, prefix: &str) -> bool {
        self.fold(text).starts_with(&self.fold(prefix))
    }

    /// `endsWith` — whether `text` ends with `suffix`.
    pub fn ends_with(&self, text: &str, suffix: &str) -> bool {
        self.fold(text).ends_with(&self.fold(suffix))
    }

    fn fold(&self, s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for ch in s.chars() {
            if ch.is_ascii() {
                out.push(if self.sensitivity.ignores_case() {
                    ch.to_ascii_lowercase()
                } else {
                    ch
                });
                continue;
            }
            let ch = if self.sensitivity.ignores_accents() {
                unaccent(ch)
            } else {
                ch
            };
            if self.sensitivity.ignores_case() {
                out.extend(ch.to_lowercase());
            } else {
                out.push(ch);
            }
        }
        out
    }
}

/// A search query folded once by [`Filter::query`]. A blank query matches everything.
#[cfg(any(feature = "components", test))]
pub(crate) struct FilterQuery {
    filter: Filter,
    needle: Option<String>,
}

#[cfg(any(feature = "components", test))]
impl FilterQuery {
    /// Whether `text` holds the query anywhere, as [`Filter::contains`] decides it.
    pub(crate) fn matches(&self, text: &str) -> bool {
        self.needle
            .as_ref()
            .is_none_or(|needle| self.filter.fold(text).contains(needle))
    }
}

fn unaccent(ch: char) -> char {
    const FOLD: &[(char, char, &str)] = &[
        ('\u{00C0}', '\u{00C5}', "AAAAAA"),
        ('\u{00C8}', '\u{00CB}', "EEEE"),
        ('\u{00CC}', '\u{00CF}', "IIII"),
        ('\u{00D2}', '\u{00D6}', "OOOOO"),
        ('\u{00D9}', '\u{00DC}', "UUUU"),
        ('\u{00E0}', '\u{00E5}', "aaaaaa"),
        ('\u{00E8}', '\u{00EB}', "eeee"),
        ('\u{00EC}', '\u{00EF}', "iiii"),
        ('\u{00F2}', '\u{00F6}', "ooooo"),
        ('\u{00F9}', '\u{00FC}', "uuuu"),
    ];
    match ch {
        '\u{00C7}' => 'C',
        '\u{00E7}' => 'c',
        '\u{00D1}' => 'N',
        '\u{00F1}' => 'n',
        '\u{00DD}' | '\u{0178}' => 'Y',
        '\u{00FD}' | '\u{00FF}' => 'y',
        '\u{00D8}' => 'O',
        '\u{00F8}' => 'o',
        _ => {
            for (first, last, bases) in FOLD {
                if ch >= *first && ch <= *last {
                    let at = ch as u32 - *first as u32;
                    if let Some(base) = bases.chars().nth(at as usize) {
                        return base;
                    }
                }
            }
            ch
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitivity_levels_match_ecma402_contract() {
        let base = Filter::new(Sensitivity::Base);
        assert!(base.contains("Café", "cafe"));
        assert!(base.contains("CAFE", "café"));

        let accent = Filter::new(Sensitivity::Accent);
        assert!(accent.contains("Café", "CAFÉ"));
        assert!(!accent.contains("Café", "cafe"));

        let case = Filter::new(Sensitivity::Case);
        assert!(case.contains("Café", "Cafe"));
        assert!(!case.contains("Café", "cafe"));

        let variant = Filter::new(Sensitivity::Variant);
        assert!(variant.contains("Café", "Café"));
        assert!(!variant.contains("Café", "Cafe"));
        assert!(!variant.contains("Café", "café"));
    }

    #[test]
    fn ascii_folds_like_unaccent_and_lowercase() {
        for byte in 0..=0x7F_u8 {
            let ch = char::from(byte);
            assert_eq!(unaccent(ch), ch);
            let lower: String = ch.to_lowercase().collect();
            for sensitivity in Sensitivity::ALL {
                let expected = if sensitivity.ignores_case() {
                    lower.clone()
                } else {
                    ch.to_string()
                };
                assert_eq!(Filter::new(sensitivity).fold(&ch.to_string()), expected);
            }
        }
    }

    #[test]
    fn folded_query_agrees_with_contains() {
        let texts = [
            "",
            " ",
            "Café Latte",
            "CAFE",
            "Ñandú",
            "Ångström",
            "İstanbul",
            "straße",
            "ΔΈΛΤΑ",
            "東京 Tower",
            "e\u{301}clair",
        ];
        let queries = [
            "cafe", "É", " l", "ñ", "ANG", "i", "i\u{307}", "SS", "ß", "δέ", "京", "e\u{301}",
        ];
        for sensitivity in Sensitivity::ALL {
            let filter = Filter::new(sensitivity);
            for query in queries {
                let folded = filter.query(query);
                for text in texts {
                    assert_eq!(
                        folded.matches(text),
                        filter.contains(text, query),
                        "{sensitivity:?}: `{query}` in `{text}`"
                    );
                }
            }
            for blank in ["", " ", "\t\n"] {
                assert!(texts.iter().all(|text| filter.query(blank).matches(text)));
            }
        }
    }

    #[test]
    fn starts_ends_default_and_non_latin() {
        let f = Filter::default();
        assert_eq!(Sensitivity::default(), Sensitivity::Base);
        assert!(f.contains("Ñandú", "nandu"));
        assert!(f.starts_with("Ångström", "ang"));
        assert!(!f.starts_with("Ångström", "strom"));
        assert!(f.ends_with("Ångström", "STROM"));
        assert!(!f.ends_with("Ångström", "ang"));
        assert!(f.contains("Δέλτα", "Δέλτα"));
        assert!(f.contains("東京", "東京"));
        for s in Sensitivity::ALL {
            assert!(!s.label().is_empty());
        }
    }
}
