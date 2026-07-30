use crate::RantError;
use crate::fragments::{FragmentModifier, ModifiedFragment};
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
    fn do_mod<F: FnOnce(String) -> String, M: FragmentModifier<ModKey = RantModifier>>(
        f: F,
        fragment: ModifiedFragment<M>,
    ) -> Result<ModifiedFragment<M>, RantError> {
        if let ModifiedFragment::Fixed(s) = fragment {
            let o = f(s);
            Ok(ModifiedFragment::new_fixed(o))
        } else {
            Err(RantError::KeyModError {
                modifier: format!("{}", RantModifier::An),
                key: format!("{:?}", fragment),
            })
        }
    }
}

impl FragmentModifier for RantModifiers {
    type ModKey = RantModifier;

    fn modify<M: FragmentModifier<ModKey = RantModifier>>(
        &self,
        modifier: &RantModifier,
        input: ModifiedFragment<M>,
    ) -> Result<ModifiedFragment<M>, RantError> {
        match modifier {
            RantModifier::AllCaps => RantModifiers::do_mod(lib::all_caps, input),
            RantModifier::An => RantModifiers::do_mod(lib::prepend_an, input),
            RantModifier::Bee => RantModifiers::do_mod(lib::bee_speak, input),
            RantModifier::TitleCase => RantModifiers::do_mod(lib::title_case, input),
            RantModifier::Comma => RantModifiers::do_mod(lib::comma, input),
            RantModifier::Ed => RantModifiers::do_mod(lib::past_tense, input),
            RantModifier::Plural => RantModifiers::do_mod(lib::pluralize, input),
            RantModifier::Possessive => RantModifiers::do_mod(lib::possessive, input),
            RantModifier::PluralPossessive => RantModifiers::do_mod(lib::plural_possessive, input),
            RantModifier::Quotes => RantModifiers::do_mod(lib::quotes, input),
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
            if is_consonant(first_letter) {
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
        format!(r#"{}"#, s)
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
        let mut rev_chars = s.chars().rev();
        match rev_chars.next() {
            None => String::new(),
            Some('y') if !is_consonant(rev_chars.next().unwrap_or_default()) => format!("{}s", s),
            Some('y') => format!("{}ies", but_last(s.as_str())),
            Some('x') => format!("{}en", s),
            Some('z') | Some('h') => format!("{}es", s),
            _ => format!("{}s", s),
        }
    }

    // `ed` in tracery
    pub(super) fn past_tense(s: String) -> String {
        if let Some((s, rest)) = s.split_once(' ') {
            let mut rev_chars = s.chars().rev();
            let new_s = match rev_chars.next() {
                None => String::new(),
                Some('y') if is_consonant(rev_chars.next().unwrap_or_default()) => {
                    format!("{}ied", but_last(s))
                }
                Some('e') => format!("{}d", s),
                Some(_) => format!("{}ed", s),
            };
            format!("{} {}", new_s, String::from(rest))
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
        s.strip_prefix(|_: char| true)
            .unwrap_or_default()
            .to_string()
    }
}
