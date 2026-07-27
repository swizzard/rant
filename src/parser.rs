use crate::{BasicSubContext, Fragment, Fragments, RantError, TrackingSubContext};
use regex::Regex;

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
}
