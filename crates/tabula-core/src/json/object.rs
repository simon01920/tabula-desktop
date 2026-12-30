// SPDX-License-Identifier: MIT OR Apache-2.0
//! Members of a JSON object.

use std::ops::Index;

use super::Json;

/// Members of a JSON object, always in the canonical key order (UTF-8 bytes).
///
/// A sorted vector, not a tree map: a map node costs over 600 bytes even for one member, which let a small file
/// with many tiny objects fill the memory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object(Vec<(String, Json)>);

impl Object {
    pub const fn new() -> Self {
        Object(Vec::new())
    }

    /// Of equal keys the first one stays.
    pub(super) fn from_members(mut members: Vec<(String, Json)>) -> Self {
        members.sort_by(|a, b| a.0.cmp(&b.0));
        members.dedup_by(|later, first| later.0 == first.0);
        members.shrink_to_fit();
        Object(members)
    }

    fn find(&self, key: &str) -> Result<usize, usize> {
        self.0
            .binary_search_by(|(other, _)| other.as_str().cmp(key))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        self.find(key).ok().map(|index| &self.0[index].1)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Json> {
        self.find(key).ok().map(|index| &mut self.0[index].1)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.find(key).is_ok()
    }

    /// Sets `key` and returns the value it had.
    pub fn insert(&mut self, key: String, value: Json) -> Option<Json> {
        match self.find(&key) {
            Ok(index) => Some(std::mem::replace(&mut self.0[index].1, value)),
            Err(index) => {
                self.0.insert(index, (key, value));
                None
            }
        }
    }

    pub fn remove(&mut self, key: &str) -> Option<Json> {
        self.find(key).ok().map(|index| self.0.remove(index).1)
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Json)> {
        self.0.iter().map(|(key, value)| (key, value))
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.0.iter().map(|(key, _)| key)
    }

    pub fn values(&self) -> impl Iterator<Item = &Json> {
        self.0.iter().map(|(_, value)| value)
    }

    /// The members whose key passes `keep`, copied.
    pub(crate) fn filtered(&self, keep: impl Fn(&str) -> bool) -> Object {
        Object(
            self.0
                .iter()
                .filter(|(key, _)| keep(key))
                .cloned()
                .collect(),
        )
    }

    /// Moves the members whose key passes `take` out of this object.
    pub(crate) fn split_off(&mut self, take: impl Fn(&str) -> bool) -> Object {
        Object(self.0.extract_if(.., |(key, _)| take(key)).collect())
    }
}

impl FromIterator<(String, Json)> for Object {
    fn from_iter<I: IntoIterator<Item = (String, Json)>>(members: I) -> Self {
        Self::from_members(members.into_iter().collect())
    }
}

impl<const N: usize> From<[(String, Json); N]> for Object {
    fn from(members: [(String, Json); N]) -> Self {
        members.into_iter().collect()
    }
}

impl Index<&str> for Object {
    type Output = Json;

    /// Panics when there is no such member, like the maps of the standard library.
    fn index(&self, key: &str) -> &Json {
        match self.get(key) {
            Some(value) => value,
            None => panic!("no member with this key"),
        }
    }
}
