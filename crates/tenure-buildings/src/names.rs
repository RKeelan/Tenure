//! A map from names that keeps them in the order a JavaScript object does.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, Error, MapAccess, Visitor};

/// A map from names, in the order that JavaScript goes through an object's keys. Whole numbers come
/// first, from the least, and then the other names in the order they were written.
///
/// The order matters where the generator takes the first entry, or reports one fault after another.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Names<T> {
    entries: Vec<(String, T)>,
    /// Places in `entries`, in the order of their names, to look a name up by
    sorted: Vec<usize>,
}

/// Replacements for names
pub type Swap = Names<String>;

/// A name given twice
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repeated(pub String);

impl<T> Names<T> {
    /// Fails if a name is given twice.
    pub fn new(mut entries: Vec<(String, T)>) -> Result<Self, Repeated> {
        entries.sort_by_key(|(name, _)| index(name).map_or((true, 0), |i| (false, i)));
        let mut sorted: Vec<usize> = (0..entries.len()).collect();
        sorted.sort_by(|&a, &b| entries[a].0.cmp(&entries[b].0));
        let name = |i: usize| &entries[i].0;
        if let Some(pair) = sorted.windows(2).find(|w| name(w[0]) == name(w[1])) {
            return Err(Repeated(name(pair[0]).clone()));
        }
        Ok(Self { entries, sorted })
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        let found = self
            .sorted
            .binary_search_by(|&i| self.entries[i].0.as_str().cmp(name));
        found.ok().map(|at| &self.entries[self.sorted[at]].1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
        self.entries
            .iter()
            .map(|(name, item)| (name.as_str(), item))
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.iter().map(|(name, _)| name)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.iter().map(|(_, item)| item)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The same names with other items
    pub fn map<'a, U>(&'a self, mut f: impl FnMut(&'a str, &'a T) -> U) -> Names<U> {
        let entries = self
            .iter()
            .map(|(name, item)| (name.to_owned(), f(name, item)));
        Names {
            entries: entries.collect(),
            sorted: self.sorted.clone(),
        }
    }
}

/// The number that JavaScript takes a name to be as a place in an array
fn index(name: &str) -> Option<u32> {
    let plain = name == "0" || !name.starts_with(['0', '+']);
    let number = name.parse().ok().filter(|_| plain);
    number.filter(|&i| i < u32::MAX)
}

impl<T> Default for Names<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            sorted: Vec::new(),
        }
    }
}

impl fmt::Display for Repeated {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "\"{}\" is given twice", self.0)
    }
}

impl std::error::Error for Repeated {}

impl<T: serde::Serialize> serde::Serialize for Names<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Names<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Entries<T> {
            type Value = Names<T>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a map from names")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Names<T>, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    entries.push(entry);
                }
                Names::new(entries).map_err(A::Error::custom)
            }
        }
        deserializer.deserialize_map(Entries(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> serde_json::Result<Names<u8>> {
        serde_json::from_str(text)
    }

    #[test]
    fn names_are_looked_up_whatever_their_order() {
        let names = read(r#"{"post": 1, "10": 2, "beam": 3, "9": 4}"#).unwrap();
        assert_eq!(
            names.keys().collect::<Vec<_>>(),
            ["9", "10", "post", "beam"]
        );
        let found = ["post", "10", "beam", "9", "sill"].map(|name| names.get(name).copied());
        assert_eq!(found, [Some(1), Some(2), Some(3), Some(4), None]);
        assert_eq!((names.len(), names.is_empty()), (4, false));
        assert_eq!(names.map(|_, n| n * 2).get("beam"), Some(&6));
        assert_eq!(
            serde_json::to_string(&names).unwrap(),
            r#"{"9":4,"10":2,"post":1,"beam":3}"#
        );
    }

    #[test]
    fn a_name_given_twice_is_refused() {
        let error = read(r#"{"post": 1, "beam": 2, "post": 1}"#).unwrap_err();
        assert!(
            error.to_string().starts_with("\"post\" is given twice"),
            "{error}"
        );
    }
}
