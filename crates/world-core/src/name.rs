//! The names a history repeats: the keys its changes set and its events
//! say things under.
//!
//! A World records tens of thousands of events in its years, and the same
//! few hundred names in nearly all of them. Each name is therefore held
//! once and shared, so a long history costs what it says, not how often it
//! says it.

use std::borrow::Borrow;
use std::collections::HashSet;
use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, OnceLock, RwLock};

/// A key as a history holds it: text like any other, one copy of which is
/// shared by everything that names it.
#[derive(Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Name(Arc<str>);

/// How many different names are shared. A World's rules use a few hundred;
/// past this (a file that names every key differently), a name is held by
/// what names it alone, so the shared ones cannot grow without end.
const SHARED: usize = 4096;

fn shared() -> &'static RwLock<HashSet<Arc<str>>> {
    static NAMES: OnceLock<RwLock<HashSet<Arc<str>>>> = OnceLock::new();
    NAMES.get_or_init(RwLock::default)
}

impl Name {
    pub fn new(name: &str) -> Self {
        let known = shared()
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(name) = known.get(name) {
            return Self(Arc::clone(name));
        }
        let full = known.len() >= SHARED;
        drop(known);
        if full {
            return Self(name.into());
        }
        let mut known = shared()
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(name) = known.get(name) {
            return Self(Arc::clone(name));
        }
        let name: Arc<str> = name.into();
        known.insert(Arc::clone(&name));
        Self(name)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0, f)
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.0, f)
    }
}

impl From<&str> for Name {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl From<String> for Name {
    fn from(name: String) -> Self {
        Self::new(&name)
    }
}

impl From<&String> for Name {
    fn from(name: &String) -> Self {
        Self::new(name)
    }
}

impl From<Name> for String {
    fn from(name: Name) -> Self {
        name.0.as_ref().to_owned()
    }
}

impl PartialEq<str> for Name {
    fn eq(&self, other: &str) -> bool {
        &*self.0 == other
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        &*self.0 == *other
    }
}

impl PartialEq<Name> for &str {
    fn eq(&self, other: &Name) -> bool {
        other == self
    }
}

impl PartialEq<String> for Name {
    fn eq(&self, other: &String) -> bool {
        &*self.0 == other.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_held_once_however_often_it_is_named() {
        let first = Name::new("test.held.once");
        let again = Name::from("test.held.once".to_string());
        assert!(Arc::ptr_eq(&first.0, &again.0));
        assert_eq!(first, again);
        assert_eq!(first, "test.held.once");
        assert!(Name::new("a") < Name::new("b"));
    }
}
