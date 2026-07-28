use rand::{Rng, seq::IndexedRandom};
use std::collections::HashMap;
use std::hash::Hash;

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
    K: Eq + Hash + Clone,
    O: Clone,
{
    pub fn new(subs: HashMap<K, Vec<O>>) -> Self {
        Self { subs }
    }
    pub fn subs(&self) -> HashMap<K, Vec<O>> {
        self.subs.clone()
    }
    fn sub<R: Rng>(&self, rng: &mut R, key: &K) -> Option<O> {
        self.subs
            .get(key)
            .map(|v| v.choose(rng))
            .flatten()
            .map(|s| s.clone())
    }
}

impl<Ke, O> SubContext for BasicSubContext<Ke, O>
where
    Ke: Eq + Hash + Clone,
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
    pub fn subs(&self) -> HashMap<K, Vec<O>> {
        self.subs.clone()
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
