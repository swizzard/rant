use crate::RantError;
use crate::fragments::{FragmentsModifier, ModifiedFragment, ModifiedFragments};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RantModifier {
    AllCaps,
    An,
    Bee,
    TitleCase,
    Comma,
    Ed,
    Plural,
    Possessive,
    PluralPossessive,
    Quotes,
}

impl RantModifier {
    fn as_key_mod(&self) -> &str {
        match self {
            Self::AllCaps => "cap",
            Self::An => "a",
            Self::Bee => "bee",
            Self::Comma => "com",
            Self::TitleCase => "tit",
            Self::Ed => "ed",
            Self::Plural => "plu",
            Self::Possessive => "pos",
            Self::PluralPossessive => "pp",
            Self::Quotes => "quo",
        }
    }
}

impl fmt::Display for RantModifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        match self {
            Self::AllCaps => f.write_str("all caps"),
            Self::An => f.write_str("a(n)"),
            Self::Bee => f.write_str("beespeak"),
            Self::TitleCase => f.write_str("title cased"),
            Self::Comma => f.write_str("(,)"),
            Self::Ed => f.write_str("past tense"),
            Self::Plural => f.write_str("plural"),
            Self::Possessive => f.write_str("possessive"),
            Self::PluralPossessive => f.write_str("plural and possessive"),
            Self::Quotes => f.write_str("in quotes"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RantModifiers;

impl RantModifiers {
    fn do_mod_first<F: FnOnce(String) -> String, M: FragmentsModifier<ModKey = RantModifier>>(
        f: F,
        fragments: ModifiedFragments<M>,
    ) -> Result<ModifiedFragments<M>, RantError> {
        if let Some((ModifiedFragment::Fixed(s), rest)) = fragments.split_first_fixed() {
            let o = f(s);
            let mut frags = vec![ModifiedFragment::new_fixed(o)];
            frags.extend_from_slice(rest);
            Ok(ModifiedFragments::new(frags))
        } else {
            Err(RantError::KeyModError {
                modifier: format!("{}", RantModifier::An),
                key: format!("{:?}", fragments),
            })
        }
    }
    fn do_mod_last<F: FnOnce(String) -> String, M: FragmentsModifier<ModKey = RantModifier>>(
        f: F,
        fragments: ModifiedFragments<M>,
    ) -> Result<ModifiedFragments<M>, RantError> {
        if let Some((first, ModifiedFragment::Fixed(s))) = fragments.split_last_fixed() {
            let o = ModifiedFragment::new_fixed(f(s));
            let mut frags = Vec::from(first);
            frags.push(o);
            Ok(ModifiedFragments::new(frags))
        } else {
            Err(RantError::KeyModError {
                modifier: format!("{}", RantModifier::An),
                key: format!("{:?}", fragments),
            })
        }
    }
    fn do_mod_all<F: FnMut(String) -> String, M: FragmentsModifier<ModKey = RantModifier>>(
        mut f: F,
        fragments: ModifiedFragments<M>,
    ) -> Result<ModifiedFragments<M>, RantError> {
        Ok(ModifiedFragments::new(
            fragments
                .into_fragments()
                .into_iter()
                .map(|frg: ModifiedFragment<M>| {
                    if let ModifiedFragment::Fixed(s) = frg {
                        ModifiedFragment::new_fixed(f(s))
                    } else {
                        frg
                    }
                })
                .collect(),
        ))
    }
    fn quote_first_last<M: FragmentsModifier<ModKey = RantModifier>>(
        fragments: ModifiedFragments<M>,
    ) -> Result<ModifiedFragments<M>, RantError> {
        let l = fragments.len();
        match l {
            0 => Err(RantError::Other("empty fragmentmodifiers".into())),
            1 if let Some(ModifiedFragment::Fixed(s)) = fragments.first_fixed() => {
                Ok(ModifiedFragments::singleton_fixed(lib::quotes(s)))
            }
            2 if let Some(ModifiedFragment::Fixed(fst)) = fragments.first_fixed()
                && let Some(ModifiedFragment::Fixed(lst)) = fragments.last_fixed() =>
            {
                let fst = ModifiedFragment::new_fixed(lib::quote_start(fst));
                let lst = ModifiedFragment::new_fixed(lib::quote_end(lst));
                Ok(ModifiedFragments::new(vec![fst, lst]))
            }
            _ if let Some(ModifiedFragment::Fixed(fst)) = fragments.first_fixed()
                && let Some(ModifiedFragment::Fixed(lst)) = fragments.last_fixed() =>
            {
                let mut o = vec![ModifiedFragment::new_fixed(lib::quote_start(fst.into()))];
                let lst = ModifiedFragment::new_fixed(lib::quote_end(lst.into()));
                let middle = fragments
                    .fragments_iter()
                    .skip(1)
                    .take(l - 2)
                    .cloned()
                    .collect::<Vec<ModifiedFragment<M>>>();
                o.extend(middle);
                o.push(lst);
                Ok(ModifiedFragments::new(o))
            }
            _ => Err(RantError::IncorrectModifierError {
                modifier: "in quotes".into(),
                input: format!("{:?}", fragments),
            }),
        }
    }
}

impl FragmentsModifier for RantModifiers {
    type ModKey = RantModifier;

    fn modify<M: FragmentsModifier<ModKey = RantModifier>>(
        &self,
        modifier: &RantModifier,
        input: ModifiedFragments<M>,
    ) -> Result<ModifiedFragments<M>, RantError> {
        match modifier {
            RantModifier::AllCaps => RantModifiers::do_mod_all(lib::all_caps, input),
            RantModifier::An => RantModifiers::do_mod_first(lib::prepend_an, input),
            RantModifier::Bee => RantModifiers::do_mod_all(lib::bee_speak, input),
            RantModifier::TitleCase => RantModifiers::do_mod_first(lib::title_case, input),
            RantModifier::Comma => RantModifiers::do_mod_last(lib::comma, input),
            RantModifier::Ed => RantModifiers::do_mod_first(lib::past_tense, input),
            RantModifier::Plural => RantModifiers::do_mod_last(lib::pluralize, input),
            RantModifier::Possessive => RantModifiers::do_mod_last(lib::possessive, input),
            RantModifier::PluralPossessive => {
                RantModifiers::do_mod_last(lib::plural_possessive, input)
            }
            RantModifier::Quotes => RantModifiers::quote_first_last(input),
        }
    }
    fn format_key<W: fmt::Write>(
        modifier: &Option<RantModifier>,
        input: &str,
        writer: &mut W,
    ) -> Result<(), RantError> {
        if let Some(m) = modifier {
            writer
                .write_fmt(format_args!("#{}.{}#", m.as_key_mod(), input))
                .map_err(|e| RantError::Other(format!("{}", e)))
        } else {
            writer
                .write_fmt(format_args!("#{}#", input))
                .map_err(|e| RantError::Other(format!("{}", e)))
        }
    }
}

pub(super) mod lib {

    // `capitalizeAll` in tracery
    pub(super) fn all_caps(s: String) -> String {
        s.to_uppercase()
    }
    // `a` in tracery
    pub(super) fn prepend_an(s: String) -> String {
        if let Some(first_letter) = s.chars().next() {
            if is_consonant(first_letter) || !first_letter.is_alphabetic() {
                format!("a {}", s)
            } else {
                format!("an {}", s)
            }
        } else {
            String::new()
        }
    }
    // `capitalize` in tracery
    pub(super) fn title_case(s: String) -> String {
        let mut ch = s.chars();
        match ch.next() {
            None => String::new(),
            Some(c) => c.to_uppercase().collect::<String>() + ch.as_str(),
        }
    }
    // `inQuotes` in tracery
    pub(super) fn quotes(s: String) -> String {
        format!("\"{}\"", s)
    }
    pub(super) fn quote_start(s: String) -> String {
        format!("\"{}", s)
    }
    pub(super) fn quote_end(s: String) -> String {
        format!("{}\"", s)
    }
    // `comma` in tracery
    pub(super) fn comma(s: String) -> String {
        if matches!(
            s.chars().rev().next().unwrap_or_default(),
            ',' | '.' | '?' | '!'
        ) {
            s
        } else {
            format!("{},", s)
        }
    }
    // `beeSpeak` in tracery
    pub(super) fn bee_speak(s: String) -> String {
        s.replace("s", "zzz")
    }

    // `s` in tracery
    pub(super) fn pluralize(s: String) -> String {
        if s == String::from("ox") {
            String::from("oxen")
        } else {
            let mut rev_chars = s.chars().rev();
            match rev_chars.next() {
                None => String::new(),
                Some('y') if !is_consonant(rev_chars.next().unwrap_or_default()) => {
                    format!("{}s", s)
                }
                Some('y') => format!("{}ies", but_last(s.as_str())),
                Some('z') | Some('x') => format!("{}es", s),
                Some('h') if matches!(rev_chars.next().unwrap_or_default(), 's' | 'c') => {
                    format!("{}es", s)
                }
                _ => format!("{}s", s),
            }
        }
    }

    // `ed` in tracery
    pub(super) fn past_tense(s: String) -> String {
        let mut parts = s.split(' ');
        if let Some(s) = parts.next() {
            let mut rev_chars = s.chars().rev();
            let new_s = match rev_chars.next() {
                None => String::new(),
                Some('y') if is_consonant(rev_chars.next().unwrap_or_default()) => {
                    format!("{}ied", but_last(s))
                }
                Some('e') => format!("{}d", s),
                Some(_) => format!("{}ed", s),
            };
            let rest = parts.collect::<Vec<&str>>().join(" ");
            if rest.len() > 0 {
                format!("{} {}", new_s, rest)
            } else {
                new_s
            }
        } else {
            String::new()
        }
    }

    pub(super) fn possessive(s: String) -> String {
        if matches!(
            s.chars()
                .rev()
                .flat_map(|c| c.to_lowercase())
                .next()
                .unwrap_or_default(),
            's'
        ) {
            format!("{}'", s)
        } else {
            format!("{}'s", s)
        }
    }

    pub(super) fn plural_possessive(s: String) -> String {
        if s.len() > 0 {
            format!("{}'", pluralize(s))
        } else {
            s
        }
    }

    // `isConsonant` in tracery
    fn is_consonant(c: char) -> bool {
        c.to_lowercase()
            .next()
            .map(|c| !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
            .unwrap_or(false)
    }

    fn but_last(s: &str) -> String {
        s.strip_suffix(|_: char| true)
            .unwrap_or_default()
            .to_string()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_prepend_an() {
            assert_eq!(
                String::from("an Elephant"),
                prepend_an(String::from("Elephant")),
                "starts with vowel"
            );
            assert_eq!(
                String::from("a nitehawk"),
                prepend_an(String::from("nitehawk")),
                "starts with consonant"
            );
            assert_eq!(
                String::from("a $foo"),
                prepend_an(String::from("$foo")),
                "starts with non-alphabetic"
            );
        }
        #[test]
        fn test_title_case() {
            assert_eq!(
                String::from("Title cased"),
                title_case(String::from("title cased")),
                "starts with letter"
            );
            assert_eq!(String::new(), title_case(String::from("")), "empty string");
        }
        #[test]
        fn test_comma() {
            assert_eq!(
                String::from("lorem however,"),
                comma(String::from("lorem however")),
                "ends with letter"
            );
            assert_eq!(
                String::from("lorem however."),
                comma(String::from("lorem however.")),
                "ends with punc"
            );
        }
        #[test]
        fn test_pluralize() {
            assert_eq!(String::from("oxen"), pluralize(String::from("ox")), "ox");
            assert_eq!(String::new(), pluralize(String::from("")), "empty string");
            assert_eq!(
                String::from("convoys"),
                pluralize(String::from("convoy")),
                "vowel y"
            );
            assert_eq!(
                String::from("harpies"),
                pluralize(String::from("harpy")),
                "consonant y"
            );
            assert_eq!(String::from("fezes"), pluralize(String::from("fez")), "z");
            assert_eq!(String::from("boxes"), pluralize(String::from("box")), "x");
            assert_eq!(
                String::from("mashes"),
                pluralize(String::from("mash")),
                "sh"
            );
            assert_eq!(
                String::from("patches"),
                pluralize(String::from("patch")),
                "ch"
            );
            assert_eq!(String::from("paths"), pluralize(String::from("path")), "th");
            assert_eq!(
                String::from("hands"),
                pluralize(String::from("hand")),
                "other"
            );
        }
        #[test]
        fn test_past_tense() {
            assert_eq!(
                String::from("partied"),
                past_tense(String::from("party")),
                "y"
            );
            assert_eq!(
                String::from("partied hard"),
                past_tense(String::from("party hard")),
                "y "
            );
            assert_eq!(
                String::from("fenced"),
                past_tense(String::from("fence")),
                "e"
            );
            assert_eq!(
                String::from("handed"),
                past_tense(String::from("hand")),
                "other"
            );
        }
        #[test]
        fn test_possessive() {
            assert_eq!(String::from("fuss'"), possessive(String::from("fuss")), "s");
            assert_eq!(
                String::from("hand's"),
                possessive(String::from("hand")),
                "other"
            );
        }
    }
}
