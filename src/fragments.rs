use crate::RantError;
use std::{
    fmt::{self, Display, Formatter},
    hash::Hash,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
    pub(crate) fn new_key_unchecked(key_str: String) -> Self {
        Self::Key(key_str)
    }
}

impl Display for Fragment {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        match self {
            Self::Fixed(s) => f.write_str(s.as_str()),
            Self::Key(k) => f.write_fmt(format_args!("#{}#", k)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fragments(Vec<Fragment>);

impl Fragments {
    pub fn new(fragments: Vec<Fragment>) -> Self {
        Self(fragments)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn fragments_iter(&self) -> std::slice::Iter<'_, Fragment> {
        self.0.iter()
    }
    pub fn into_fragments(self) -> Vec<Fragment> {
        self.0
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
                out.write_fmt(format_args!("{}", fragment))?;
                if ix + 1 < l {
                    out.write_str(sep)?;
                }
            }
        } else {
            for fragment in self.0.iter() {
                out.write_fmt(format_args!("{}", fragment))?;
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

pub trait FragmentsModifier: fmt::Debug + Clone {
    type ModKey: Clone + fmt::Debug + Display + Eq + Hash;

    // this weird circular bullshit is probably a code smell
    fn modify<M: FragmentsModifier<ModKey = Self::ModKey>>(
        &self,
        modifier: &Self::ModKey,
        input: ModifiedFragments<M>,
    ) -> Result<ModifiedFragments<M>, RantError>;
    fn format_key<W: fmt::Write>(
        modifier: &Option<Self::ModKey>,
        input: &str,
        writer: &mut W,
    ) -> Result<(), RantError>;
    #[allow(unused_variables)]
    fn valid_modifier(modifier: &Self::ModKey) -> bool {
        true
    }
}

#[derive(Debug, Clone, Hash, PartialEq)]
pub enum ModifiedFragment<M: FragmentsModifier> {
    Fixed(String),
    Key {
        modifier: Option<M::ModKey>,
        key: String,
    },
}

impl<M: FragmentsModifier> ModifiedFragment<M> {
    pub fn is_fixed(&self) -> bool {
        matches!(&self, &Self::Fixed(_))
    }
    pub fn as_string(&self) -> String {
        match self {
            Self::Fixed(s) => s.clone(),
            Self::Key { modifier, key } => {
                let mut out = String::new();
                M::format_key(modifier, key.as_str(), &mut out).unwrap();
                out
            }
        }
    }
    pub(crate) fn raw_key(&self) -> String {
        if let ModifiedFragment::Key { key, .. } = self {
            key.clone()
        } else {
            panic!("raw_key called on fixed ModifiedFragment")
        }
    }
    pub(crate) fn raw_modifier(&self) -> Option<M::ModKey> {
        if let ModifiedFragment::Key { modifier, .. } = self {
            modifier.clone()
        } else {
            panic!("raw_modifier called on fixed ModifiedFragment")
        }
    }
    pub(crate) fn raw_key_and_modifier(&self) -> (String, Option<M::ModKey>) {
        if let ModifiedFragment::Key { key, modifier } = self {
            (key.clone(), modifier.clone())
        } else {
            panic!("raw_key_and_modifier called on fixed ModifiedFragment")
        }
    }

    pub fn new_fixed(fixed_str: String) -> Self {
        Self::Fixed(fixed_str)
    }
    pub(crate) fn new_key(key: String, modifier: Option<M::ModKey>) -> Self {
        Self::Key { key, modifier }
    }
}

impl<M: FragmentsModifier> Display for ModifiedFragment<M> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        match self {
            Self::Fixed(s) => f.write_str(s.as_str()),
            Self::Key { modifier, key } => {
                M::format_key(modifier, key.as_str(), f).map_err(|_| fmt::Error)
            }
        }
    }
}

#[derive(Debug, Clone, Hash, PartialEq)]
pub struct ModifiedFragments<M: FragmentsModifier>(Vec<ModifiedFragment<M>>);

impl<M: FragmentsModifier> ModifiedFragments<M> {
    pub fn new(fragments: Vec<ModifiedFragment<M>>) -> Self {
        Self(fragments)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn fragments_iter(&self) -> std::slice::Iter<'_, ModifiedFragment<M>> {
        self.0.iter()
    }
    pub fn into_fragments(self) -> Vec<ModifiedFragment<M>> {
        self.0
    }
    pub fn is_fixed(&self) -> bool {
        self.0.iter().all(|v| v.is_fixed())
    }
    pub fn singleton_fixed(fixed_str: String) -> Self {
        Self(vec![ModifiedFragment::Fixed(fixed_str)])
    }
    pub(crate) fn split_first_fixed(
        &self,
    ) -> Option<(ModifiedFragment<M>, &[ModifiedFragment<M>])> {
        if let Some(f) = self.0.first()
            && f.is_fixed()
        {
            Some((f.clone(), self.0.get(1..).unwrap_or_default()))
        } else {
            None
        }
    }

    pub(crate) fn split_last_fixed(&self) -> Option<(&[ModifiedFragment<M>], ModifiedFragment<M>)> {
        if self.0.len() == 1 {
            if self.0[0].is_fixed() {
                Some((&[], self.0[0].clone()))
            } else {
                None
            }
        } else if let Some(f) = self.0.last()
            && f.is_fixed()
        {
            Some((self.0.get(..1).unwrap_or_default(), f.clone()))
        } else {
            None
        }
    }
    pub(crate) fn first_fixed(&self) -> Option<ModifiedFragment<M>> {
        if let Some(frg) = self.0.first()
            && frg.is_fixed()
        {
            Some(frg.clone())
        } else {
            None
        }
    }
    pub(crate) fn last_fixed(&self) -> Option<ModifiedFragment<M>> {
        if let Some(frg) = self.0.last()
            && frg.is_fixed()
        {
            Some(frg.clone())
        } else {
            None
        }
    }

    #[cfg(test)]
    pub fn singleton_key(key_str: String, modifier: Option<M::ModKey>) -> Self {
        Self(vec![ModifiedFragment::Key {
            key: key_str,
            modifier,
        }])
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
                out.write_fmt(format_args!("{}", fragment))?;
                if ix + 1 < l {
                    out.write_str(sep)?;
                }
            }
        } else {
            for fragment in self.0.iter() {
                out.write_fmt(format_args!("{}", fragment))?;
            }
        }
        std::fmt::Result::Ok(())
    }
    pub(crate) fn keys_and_modifiers(&self) -> KeysAndModifiers<M> {
        let mut keys_and_mods = KeysAndModifiers::new();
        for (key, modifier) in self
            .0
            .iter()
            .filter(|f| !f.is_fixed())
            .map(ModifiedFragment::raw_key_and_modifier)
        {
            keys_and_mods.keys.push(key.clone());
            if let Some(m) = modifier {
                keys_and_mods.modifiers.push(m.clone());
            }
        }
        keys_and_mods
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeysAndModifiers<M: FragmentsModifier> {
    pub(crate) keys: Vec<String>,
    pub(crate) modifiers: Vec<M::ModKey>,
}

impl<M: FragmentsModifier> KeysAndModifiers<M> {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            modifiers: Vec::new(),
        }
    }
}
