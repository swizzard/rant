use crate::{BasicSubContext, Fragment, Fragments, Grammar, RantError, TrackingSubContext};
use regex::Regex;
use serde::{
    Deserialize, Deserializer,
    de::{self, Visitor},
};
use std::collections::{HashMap, HashSet};

struct FragmentsVisitor;

impl<'de> Visitor<'de> for FragmentsVisitor {
    type Value = Fragments;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a string")
    }
    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        parse_fragments(value).map_err(de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Fragments {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Fragments, D::Error> {
        deserializer.deserialize_str(FragmentsVisitor)
    }
}

struct GrammarVisitor;

impl<'de> Visitor<'de> for GrammarVisitor {
    type Value = Grammar;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a map whose keys are strings and whose values are arrays of strings")
    }
    fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut m: HashMap<String, Vec<Fragments>> = HashMap::new();
        let mut keys: HashSet<String> = HashSet::new();
        let mut top_keys: HashSet<String> = HashSet::new();
        while let Some((key, val)) = map.next_entry::<String, Vec<Fragments>>()? {
            for f in val.iter() {
                keys.extend(f.keys());
            }
            let tk = key.clone();
            if !top_keys.insert(tk) {
                return Err(de::Error::custom(
                    &format!("{key} already defined").as_str(),
                ));
            } else {
                m.insert(key, val);
            }
        }
        if let Some(k) = keys.difference(&top_keys).next() {
            Err(de::Error::custom(&format!("{k} not defined").as_str()))
        } else {
            Ok(Grammar(m))
        }
    }
}

impl<'de> Deserialize<'de> for Grammar {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Grammar, D::Error> {
        deserializer.deserialize_map(GrammarVisitor)
    }
}

struct BasicSubContextVisitor;

impl<'de> Visitor<'de> for BasicSubContextVisitor {
    type Value = BasicSubContext<String, Fragments>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a map whose keys are strings and whose values are arrays of strings")
    }

    fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        let Grammar(g) = GrammarVisitor.visit_map(map)?;
        Ok(BasicSubContext::new(g))
    }
}

impl<'de> Deserialize<'de> for BasicSubContext<String, Fragments> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let g = deserializer.deserialize_map(GrammarVisitor)?;
        Ok(BasicSubContext::from_grammar(g))
    }
}
struct TrackingSubContextVisitor;

impl<'de> Visitor<'de> for TrackingSubContextVisitor {
    type Value = TrackingSubContext<String, Fragments>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a map whose keys are strings and whose values are arrays of strings")
    }

    fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        let Grammar(g) = GrammarVisitor.visit_map(map)?;
        Ok(TrackingSubContext::new(g))
    }
}
impl<'de> Deserialize<'de> for TrackingSubContext<String, Fragments> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let g = deserializer.deserialize_map(GrammarVisitor)?;
        Ok(TrackingSubContext::from_grammar(g))
    }
}

pub fn parse_fragments(inp: &str) -> Result<Fragments, RantError> {
    validate_input(inp)?;
    let re = Regex::new("#").unwrap();
    let mut fragments = Vec::new();
    let mut is_key = inp.starts_with("#");
    for piece in re.split(inp) {
        if piece.len() == 0 {
            continue;
        } else {
            if is_key {
                fragments.push(Fragment::new_key_unchecked(piece.into()));
                is_key = false;
            } else {
                fragments.push(Fragment::new_fixed(piece.trim().into()));
                is_key = true;
            }
        }
    }
    Ok(Fragments::new(fragments))
}

fn validate_input(inp: &str) -> Result<(), RantError> {
    let invalid_re = Regex::new(
        r"((^|\s)(?<pre>#(?<pre_content>\w+))($|\s)|(^|\s)(?<post>(?<post_content>\w+)#)($|\s))",
    )
    .unwrap();
    if let Some(caps) = invalid_re.captures(inp) {
        let found = String::from({
            if let Some(pr) = caps.name("pre") {
                pr.as_str()
            } else if let Some(pr) = caps.name("post") {
                pr.as_str()
            } else {
                return Err(RantError::ParseError {
                    found: caps[0].into(),
                    expected: "valid input".into(),
                });
            }
        });
        let expected = format!("#{}#", {
            if let Some(pr) = caps.name("pre_content") {
                pr.as_str()
            } else if let Some(po) = caps.name("post_content") {
                po.as_str()
            } else {
                return Err(RantError::ParseError {
                    found: caps[0].into(),
                    expected: "valid input".into(),
                });
            }
        });
        Err(RantError::ParseError { expected, found })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_fragments_all_fixed() -> Result<(), RantError> {
        let s = "this is all one fixed string";
        let expected = Fragments::singleton_fixed("this is all one fixed string".into());
        let actual = parse_fragments(s)?;
        assert_eq!(expected, actual);
        Ok(())
    }
    #[test]
    fn test_parse_fragments_keys() -> Result<(), RantError> {
        let s = "you #feel# chocolate #food#";
        let expected = Fragments::new(vec![
            Fragment::new_fixed("you".into()),
            Fragment::new_key_unchecked("feel".into()),
            Fragment::new_fixed("chocolate".into()),
            Fragment::new_key_unchecked("food".into()),
        ]);
        let actual = parse_fragments(s)?;
        assert_eq!(expected, actual);
        Ok(())
    }
    #[test]
    fn test_parse_fragments_bad() -> Result<(), RantError> {
        let s = "you #feel chocolate food#";
        let expected = RantError::ParseError {
            expected: "#feel#".into(),
            found: "#feel".into(),
        };
        if let Err(actual) = parse_fragments(s) {
            assert_eq!(expected, actual);
        } else {
            panic!("#feel should've been err")
        }
        let s = "you #feel# chocolate food#";
        let expected = RantError::ParseError {
            expected: "#food#".into(),
            found: "food#".into(),
        };
        if let Err(actual) = parse_fragments(s) {
            assert_eq!(expected, actual);
            Ok(())
        } else {
            panic!("food# should've been err")
        }
    }
    #[test]
    fn test_deserialize_basic_ok() -> Result<(), serde_json::Error> {
        let s = r##"{"fruit": ["apple", "blueberry", "strawberry"], "dessert": ["#fruit# pie", "chopped #fruit#"]}"##;
        let expected_subs = HashMap::from([
            (
                "fruit".into(),
                vec![
                    Fragments::singleton_fixed("apple".into()),
                    Fragments::singleton_fixed("blueberry".into()),
                    Fragments::singleton_fixed("strawberry".into()),
                ],
            ),
            (
                "dessert".into(),
                vec![
                    Fragments::new(vec![
                        Fragment::new_key_unchecked("fruit".into()),
                        Fragment::new_fixed("pie".into()),
                    ]),
                    Fragments::new(vec![
                        Fragment::new_fixed("chopped".into()),
                        Fragment::new_key_unchecked("fruit".into()),
                    ]),
                ],
            ),
        ]);
        let expected = BasicSubContext::new(expected_subs);
        let actual: BasicSubContext<String, Fragments> = serde_json::from_str(s)?;
        assert_eq!(expected, actual);
        Ok(())
    }
    #[test]
    fn test_deserialize_basic_bad_missing() -> Result<(), serde_json::Error> {
        let s = r##"{"fruit": ["apple", "blueberry", "strawberry"], "dessert": ["#fruit# pie", "chopped #vegetable#"]}"##;
        let actual: Result<BasicSubContext<String, Fragments>, serde_json::Error> =
            serde_json::from_str(s);
        if let Err(e) = actual {
            assert_eq!(
                String::from("vegetable not defined at line 1 column 98"),
                e.to_string()
            );
        } else {
            panic!("missing key should err")
        }
        Ok(())
    }
    #[test]
    fn test_deserialize_basic_bad_dupe() -> Result<(), serde_json::Error> {
        let s = r##"{"fruit": ["apple", "blueberry", "strawberry"], "dessert": ["#fruit# pie"], "fruit": ["cherry", "mango"]}"##;
        let actual: Result<BasicSubContext<String, Fragments>, serde_json::Error> =
            serde_json::from_str(s);
        if let Err(e) = actual {
            assert_eq!(
                String::from("fruit already defined at line 1 column 105"),
                e.to_string()
            );
        } else {
            panic!("duplicate key should err")
        }
        Ok(())
    }
}
