//! What an event says beside its changes.

use crate::{Name, Value};
use std::collections::BTreeMap;

/// What an event says beside its changes: values under names, in the
/// names' order, each name once.
///
/// Most events say one to four things and are kept for as long as the
/// World lives, so they are held side by side in just the room they need:
/// a tree map takes room for eleven even to hold one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Payload(Vec<(Name, Value)>);

impl Payload {
    pub fn new() -> Self {
        Self::default()
    }

    fn place(&self, name: &str) -> Result<usize, usize> {
        self.0.binary_search_by(|(held, _)| held.as_str().cmp(name))
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.place(name).ok().map(|at| &self.0[at].1)
    }

    pub fn contains_key(&self, name: &str) -> bool {
        self.place(name).is_ok()
    }

    /// Says `value` under `name`, returning what was said there before.
    pub fn insert(&mut self, name: Name, value: Value) -> Option<Value> {
        match self.place(&name) {
            Ok(at) => Some(std::mem::replace(&mut self.0[at].1, value)),
            Err(at) => {
                self.0.insert(at, (name, value));
                None
            }
        }
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&Name, &Value)> {
        self.0.iter().map(|(name, value)| (name, value))
    }

    pub fn values(&self) -> impl ExactSizeIterator<Item = &Value> {
        self.0.iter().map(|(_, value)| value)
    }

    /// Gives back the room it does not use.
    pub(crate) fn settle(&mut self) {
        self.0.shrink_to_fit();
    }
}

impl<N: Into<Name>> FromIterator<(N, Value)> for Payload {
    fn from_iter<I: IntoIterator<Item = (N, Value)>>(said: I) -> Self {
        let mut payload = Self::new();
        for (name, value) in said {
            payload.insert(name.into(), value);
        }
        payload.settle();
        payload
    }
}

impl<N: Into<Name>, const COUNT: usize> From<[(N, Value); COUNT]> for Payload {
    fn from(said: [(N, Value); COUNT]) -> Self {
        said.into_iter().collect()
    }
}

impl From<BTreeMap<String, Value>> for Payload {
    fn from(said: BTreeMap<String, Value>) -> Self {
        said.into_iter().collect()
    }
}

impl From<&Payload> for BTreeMap<String, Value> {
    fn from(said: &Payload) -> Self {
        said.iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payload_keeps_each_name_once_and_in_order() {
        let mut said = Payload::new();
        assert_eq!(said.insert("who".into(), 2.into()), None);
        assert_eq!(said.insert("amount".into(), 5.into()), None);
        assert_eq!(said.insert("who".into(), 3.into()), Some(2.into()));
        assert_eq!(said.get("who"), Some(&3.into()));
        assert_eq!(said.get("why"), None);
        assert!(said.contains_key("amount"));
        assert_eq!(
            said.iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["amount", "who"]
        );
        let map = BTreeMap::from(&said);
        assert_eq!(Payload::from(map), said);
    }
}
