use rand::Rng;
use std::collections::HashMap;
use thiserror::Error;

mod context;
mod fragments;
mod modifiers;
mod parser;

pub use context::{BasicSubContext, SubContext, TrackingSubContext};
pub use fragments::{Fragment, Fragments, FragmentsModifier, ModifiedFragment};

#[derive(Error, Debug, PartialEq)]
pub enum RantError {
    #[error("error parsing {found}, expected {expected}")]
    ParseError { found: String, expected: String },
    #[error("key {key} not found")]
    KeyNotFoundError { key: String },
    #[error("modifier {modifier} not found")]
    ModifierNotFoundError { modifier: String },
    #[error("tried to modify ({modifier}) key {key}")]
    KeyModError { modifier: String, key: String },
    #[error("modifier {modifier} may not modify {input}")]
    IncorrectModifierError { modifier: String, input: String },
    #[error("an error has occurred: {0}")]
    Other(String),
}

impl Fragments {
    pub fn sub<R, S>(&self, rng: &mut R, ctx: &mut S) -> Self
    where
        R: Rng,
        S: SubContext<Key = String, Output = Fragments>,
    {
        let s_l = self.len();
        let mut out = Vec::with_capacity(s_l);
        for fragment in self.fragments_iter() {
            match fragment {
                Fragment::Fixed(s) => out.push(Fragment::Fixed(s.clone())),
                Fragment::Key(k) => {
                    let k2 = k.clone();
                    if let Some(subbed) = ctx.substitute(rng, k) {
                        out.append(&mut subbed.into_fragments());
                    } else {
                        out.push(Fragment::Key(k2))
                    }
                }
            }
        }
        Self::new(out)
    }
}

#[derive(Debug, Clone)]
pub struct Grammar(HashMap<String, Vec<Fragments>>);

impl BasicSubContext<String, Fragments> {
    pub fn from_grammar(Grammar(g): Grammar) -> Self {
        Self::new(g)
    }
    pub fn grammar(&self) -> Grammar {
        Grammar(self.subs())
    }
}

impl TrackingSubContext<String, Fragments> {
    pub fn from_grammar(Grammar(g): Grammar) -> Self {
        Self::new(g)
    }
    pub fn grammar(&self) -> Grammar {
        Grammar(self.subs())
    }
}
pub fn sub_until_fixed<R, S>(f: Fragments, rng: &mut R, ctx: &mut S) -> Fragments
where
    R: Rng,
    S: SubContext<Key = String, Output = Fragments>,
{
    let mut curr = f.sub(rng, ctx);
    loop {
        if curr.is_fixed() {
            break;
        } else {
            let subbed = curr.sub(rng, ctx);
            curr = subbed;
        }
    }
    curr
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[derive(Debug, Clone, Copy)]
    struct MockRng {
        data: [u8; 8],
        ix: usize,
    }

    impl MockRng {
        fn new(data: [u8; 8]) -> Self {
            Self { data, ix: 0 }
        }
        fn next_val(&mut self) -> u8 {
            let val = dbg!(self.data[self.ix]);
            if self.ix == 7 {
                self.ix = 0;
            } else {
                self.ix = self.ix + 1;
            }
            val
        }
    }

    impl rand::TryRng for MockRng {
        type Error = core::convert::Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(self.next_val() as u32)
        }
        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(self.next_val() as u64)
        }
        fn try_fill_bytes(&mut self, _dst: &mut [u8]) -> Result<(), Self::Error> {
            unimplemented!()
        }
    }
    impl SeedableRng for MockRng {
        type Seed = [u8; 8];

        fn from_seed(seed: Self::Seed) -> Self {
            Self::new(seed)
        }
    }

    #[test]
    fn test_fragments_sub_context() {
        let s: HashMap<String, Vec<Fragments>> = HashMap::from([
            (
                "fruit".into(),
                vec![
                    Fragments::singleton_fixed("apple".into()),
                    Fragments::singleton_fixed("banana".into()),
                    Fragments::singleton_fixed("cranberry".into()),
                ],
            ),
            (
                "pie".into(),
                vec![Fragments::new(vec![
                    Fragment::Key("fruit".into()),
                    Fragment::Fixed(" pie".into()),
                ])],
            ),
            (
                "person".into(),
                vec![
                    Fragments::singleton_fixed("i".into()),
                    Fragments::singleton_fixed("you".into()),
                ],
            ),
            (
                "feeling".into(),
                vec![
                    Fragments::singleton_fixed(" like ".into()),
                    Fragments::singleton_fixed(" love ".into()),
                    Fragments::singleton_fixed(" hate ".into()),
                ],
            ),
            (
                "origin".into(),
                vec![
                    Fragments::new(vec![
                        Fragment::Key("person".into()),
                        Fragment::Key("feeling".into()),
                        Fragment::Key("pie".into()),
                    ]),
                    Fragments::new(vec![
                        Fragment::Key("person".into()),
                        Fragment::Key("feeling".into()),
                        Fragment::Fixed(" cake".into()),
                    ]),
                ],
            ),
        ]);
        let mut ctx: BasicSubContext<String, Fragments> = BasicSubContext::new(s);
        let start = Fragments::new(vec![
            Fragment::Key("fruit".into()),
            Fragment::Fixed(" pie".into()),
        ]);
        let mut rng = MockRng::seed_from_u64(1u64);
        let subbed = sub_until_fixed(start, &mut rng, &mut ctx);
        let expected = String::from("apple pie");
        let actual = subbed.as_string();
        assert_eq!(expected, actual);
        let start2 = Fragments::singleton_key("origin".into());
        let expected2 = String::from("i like apple pie");
        let subbed2 = sub_until_fixed(start2, &mut rng, &mut ctx);
        let actual2 = subbed2.as_string();
        assert_eq!(expected2, actual2);
    }

    #[test]
    pub fn test_sep() {
        let frags = Fragments::new(vec![
            Fragment::Fixed("i".into()),
            Fragment::Fixed("love".into()),
            Fragment::Fixed("you".into()),
        ]);
        let expected = String::from("i love you");
        let actual = frags.as_string_sep(" ");
        assert_eq!(expected, actual);
    }
}
