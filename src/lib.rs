use rand::{Rng, seq::IndexedRandom};
use std::collections::HashMap;
use std::hash::Hash;
use thiserror::Error;

mod parser;

#[derive(Error, Debug, PartialEq)]
pub enum RantError {
    #[error("error parsing {found}, expected {expected}")]
    ParseError { found: String, expected: String },
    #[error("key {key} not found")]
    KeyNotFoundError { key: String },
}

pub trait SubContext {
    type Key: Eq + Hash + ?Sized;
    type Output;

    fn substitute<R>(&mut self, rng: &mut R, key: &Self::Key) -> Option<Self::Output>
    where
        R: Rng;
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicSubContext<K, O>
where
    K: Eq + Hash,
    O: Clone,
{
    subs: HashMap<K, Vec<O>>,
}

impl<K, O> BasicSubContext<K, O>
where
    K: Eq + Hash,
    O: Clone,
{
    pub fn new(subs: HashMap<K, Vec<O>>) -> Self {
        Self { subs }
    }
    fn sub<R: Rng>(&self, rng: &mut R, key: &K) -> Option<O> {
        self.subs
            .get(key)
            .map(|v| v.choose(rng))
            .flatten()
            .map(|s| s.clone())
    }
}

impl BasicSubContext<String, Fragments> {
    pub fn from_grammar(Grammar(g): Grammar) -> Self {
        Self::new(g)
    }
    pub fn grammar(&self) -> Grammar {
        Grammar(self.subs.clone())
    }
}

impl<Ke, O> SubContext for BasicSubContext<Ke, O>
where
    Ke: Eq + Hash,
    O: Clone,
{
    type Key = Ke;
    type Output = O;

    fn substitute<R: Rng>(&mut self, rng: &mut R, key: &Ke) -> Option<Self::Output> {
        self.sub(rng, key)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrackingSubContext<K, O>
where
    K: Eq + Hash,
    O: Clone,
{
    subs: HashMap<K, Vec<O>>,
    seen: HashMap<K, O>,
}

impl<K, O> TrackingSubContext<K, O>
where
    K: Eq + Hash + Clone,
    O: Clone,
{
    pub fn new(subs: HashMap<K, Vec<O>>) -> Self {
        let cap = subs.len();
        Self {
            subs,
            seen: HashMap::with_capacity(cap),
        }
    }
    fn sub<R: Rng>(&mut self, rng: &mut R, key: &K) -> Option<O> {
        if let Some(already) = self.seen.get(key) {
            Some(already.clone())
        } else {
            if let Some(chosen) = self
                .subs
                .get(key)
                .map(|v| v.choose(rng).map(|s| s.clone()))
                .flatten()
            {
                let ch = chosen.clone();
                self.seen.insert(key.clone(), ch);
                Some(chosen)
            } else {
                None
            }
        }
    }
}

impl TrackingSubContext<String, Fragments> {
    pub fn from_grammar(Grammar(g): Grammar) -> Self {
        Self::new(g)
    }
    pub fn grammar(&self) -> Grammar {
        Grammar(self.subs.clone())
    }
}

impl<K, O> SubContext for TrackingSubContext<K, O>
where
    K: Eq + Hash + Clone,
    O: Clone,
{
    type Key = K;
    type Output = O;

    fn substitute<R: Rng>(&mut self, rng: &mut R, key: &K) -> Option<Self::Output> {
        self.sub(rng, key)
    }
}

#[derive(Debug, Clone, Eq, Hash)]
pub enum Fragment {
    Fixed(String),
    Key(String),
}

impl Fragment {
    pub fn is_fixed(&self) -> bool {
        matches!(&self, &Self::Fixed(_))
    }
    pub fn as_string(&self) -> String {
        match self {
            Fragment::Fixed(s) => s.clone(),
            Fragment::Key(k) => format!("#{}#", k),
        }
    }
    pub(crate) fn raw_key(&self) -> String {
        if let Fragment::Key(s) = self {
            s.clone()
        } else {
            panic!("raw_key called on fixed fragment")
        }
    }
    pub fn new_fixed(fixed_str: String) -> Self {
        Self::Fixed(fixed_str)
    }
    pub fn new_key(key_str: String) -> Result<Self, RantError> {
        if key_str.starts_with("#") && key_str.ends_with("#") && key_str.len() > 2 {
            let stripped = key_str
                .strip_prefix("#")
                .and_then(|s| s.strip_suffix("#"))
                .unwrap()
                .into();
            Ok(Self::Key(stripped))
        } else {
            let expected = format!("#{}#", key_str);
            Err(RantError::ParseError {
                found: key_str,
                expected,
            })
        }
    }
    pub(crate) fn new_key_unchecked(key_str: String) -> Self {
        Self::Key(key_str)
    }
}

impl PartialEq for Fragment {
    fn eq(&self, other: &Self) -> bool {
        match self {
            Self::Fixed(s) => {
                if let Self::Fixed(o) = other {
                    s == o
                } else {
                    false
                }
            }
            Self::Key(k) => {
                if let Self::Key(o) = other {
                    k == o
                } else {
                    false
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fragments(Vec<Fragment>);

impl Fragments {
    pub fn new(fragments: Vec<Fragment>) -> Self {
        Self(fragments)
    }
    pub fn is_fixed(&self) -> bool {
        self.0.iter().all(|v| v.is_fixed())
    }
    pub fn singleton_fixed(fixed_str: String) -> Self {
        Self(vec![Fragment::Fixed(fixed_str)])
    }
    #[cfg(test)]
    pub fn singleton_key(key_str: String) -> Self {
        Self(vec![Fragment::Key(key_str)])
    }

    pub fn sub<R, S>(&self, rng: &mut R, ctx: &mut S) -> Self
    where
        R: Rng,
        S: SubContext<Key = String, Output = Fragments>,
    {
        let s_l = self.0.len();
        let mut out = Vec::with_capacity(s_l);
        for fragment in self.0.iter() {
            match fragment {
                Fragment::Fixed(s) => out.push(Fragment::Fixed(s.clone())),
                Fragment::Key(k) => {
                    let k2 = k.clone();
                    if let Some(mut subbed) = ctx.substitute(rng, k) {
                        out.append(&mut subbed.0);
                    } else {
                        out.push(Fragment::Key(k2))
                    }
                }
            }
        }
        Self(out)
    }
    pub fn as_string(&self) -> String {
        let mut s = String::new();
        self.write_to(&mut s, None).unwrap();
        s
    }
    pub fn as_string_sep(&self, sep: &'static str) -> String {
        let mut s = String::new();
        self.write_to(&mut s, Some(sep)).unwrap();
        s
    }
    pub fn write_to<W: std::fmt::Write>(
        &self,
        out: &mut W,
        sep: Option<&'static str>,
    ) -> std::fmt::Result {
        if let Some(sep) = sep {
            let l = self.0.len();
            for (ix, fragment) in self.0.iter().enumerate() {
                match fragment {
                    Fragment::Fixed(s) => out.write_str(s.as_str())?,
                    Fragment::Key(k) => out.write_str(k.as_str())?,
                };
                if ix + 1 < l {
                    out.write_str(sep)?;
                }
            }
        } else {
            for fragment in self.0.iter() {
                match fragment {
                    Fragment::Fixed(s) => out.write_str(s.as_str())?,
                    Fragment::Key(k) => out.write_str(k.as_str())?,
                };
            }
        }
        std::fmt::Result::Ok(())
    }
    pub(crate) fn keys(&self) -> Vec<String> {
        self.0
            .iter()
            .filter(|f| !f.is_fixed())
            .map(Fragment::raw_key)
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Grammar(HashMap<String, Vec<Fragments>>);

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
    #[ignore]
    fn test_basic_sub_context() {
        let s = HashMap::from([(
            "fruit".into(),
            vec![
                "kiwi".into(),
                "strawberry".into(),
                "orange".into(),
                "grape".into(),
                "pear".into(),
                "peach".into(),
                "plum".into(),
                "nectarine".into(),
                "mango".into(),
            ],
        )]);
        let ctx: BasicSubContext<String, String> = BasicSubContext::new(s);
        let mut rng = MockRng::seed_from_u64(1u64);
        if let Some(chosen) = ctx.sub(&mut rng, &"fruit".into()) {
            assert_eq!(String::from("kiwi"), chosen);
        } else {
            panic!("bad sub")
        };
        dbg!(ctx.sub(&mut rng, &"fruit".into()));
        if let Some(second) = ctx.sub(&mut rng, &"fruit".into()) {
            assert_eq!(String::from("plum"), second);
        } else {
            panic!("bad sub")
        };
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
                vec![Fragments(vec![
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
                    Fragments(vec![
                        Fragment::Key("person".into()),
                        Fragment::Key("feeling".into()),
                        Fragment::Key("pie".into()),
                    ]),
                    Fragments(vec![
                        Fragment::Key("person".into()),
                        Fragment::Key("feeling".into()),
                        Fragment::Fixed(" cake".into()),
                    ]),
                ],
            ),
        ]);
        let mut ctx: BasicSubContext<String, Fragments> = BasicSubContext::new(s);
        let start = Fragments(vec![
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
        let frags = Fragments(vec![
            Fragment::Fixed("i".into()),
            Fragment::Fixed("love".into()),
            Fragment::Fixed("you".into()),
        ]);
        let expected = String::from("i love you");
        let actual = frags.as_string_sep(" ");
        assert_eq!(expected, actual);
    }
}
