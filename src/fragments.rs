use crate::RantError;
use std::hash::Hash;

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
