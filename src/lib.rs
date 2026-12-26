#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]

use core::{
    borrow::Borrow,
    cmp::Ordering,
    hash::{Hash, Hasher},
};

/// A wrapper that compares, orders, and hashes a value by a custom key.
///
/// Only the key is used.
/// The value does not need to implement [`Eq`], [`Ord`], or [`Hash`].
///
/// Two items with equal keys are equal, even if their values differ.
///
/// # Examples
///
/// ```
/// use by_key::ByKey;
///
/// let a = ByKey::new("Hello", 1);
/// let b = ByKey::new("world", 1);
/// let c = ByKey::new("Hello", 2);
///
/// assert_eq!(a, b); // Same key
/// assert!(a < c); // Ordered by key
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct ByKey<T, K> {
    /// The wrapped value.
    pub value: T,

    /// The key used for comparison and hashing.
    pub key: K,
}

impl<T, K> ByKey<T, K> {
    /// Creates a new instance from a value and its key.
    #[must_use]
    pub const fn new(value: T, key: K) -> Self {
        Self { value, key }
    }
}

impl<T, K: PartialEq> PartialEq for ByKey<T, K> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl<T, K: Eq> Eq for ByKey<T, K> {}

impl<T, K: PartialOrd> PartialOrd for ByKey<T, K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.key.partial_cmp(&other.key)
    }
}

impl<T, K: Ord> Ord for ByKey<T, K> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

impl<T, K: Hash> Hash for ByKey<T, K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

// `Eq`, `Ord`, and `Hash` use only the key, so `Borrow` is safe here.
// This lets sets like `HashSet` and `BTreeSet` search by key.
impl<T, K> Borrow<K> for ByKey<T, K> {
    fn borrow(&self) -> &K {
        &self.key
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::prelude::v1::*;

    use super::ByKey;
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::collections::{BTreeSet, BinaryHeap, HashSet};
    use std::hash::{Hash, Hasher};

    /// A value type with no `Eq`, `Ord` or `Hash`.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Opaque(f64);

    fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn equality_uses_only_the_key() {
        assert!(ByKey::new(Opaque(1.0), 1) == ByKey::new(Opaque(2.0), 1));
        assert!(ByKey::new(Opaque(1.0), 1) != ByKey::new(Opaque(1.0), 2));
    }

    #[test]
    fn ordering_uses_only_the_key() {
        // The values are in the opposite order of the keys.
        let small = ByKey::new("z", 1);
        let large = ByKey::new("a", 2);

        assert_eq!(small.cmp(&large), Ordering::Less);
        assert_eq!(large.cmp(&small), Ordering::Greater);
        assert_eq!(small.cmp(&small), Ordering::Equal);
        assert!(small < large && small <= large);
        assert!(large > small && large >= small);
    }

    #[test]
    fn partial_ordering_follows_the_key() {
        let one = ByKey::new((), 1.0);
        let nan = ByKey::new((), f64::NAN);

        assert_eq!(one.partial_cmp(&one), Some(Ordering::Equal));
        assert_eq!(one.partial_cmp(&nan), None);
        assert!(nan != nan);
    }

    #[test]
    fn hash_is_the_same_as_the_key_hash() {
        // `Borrow` needs this rule.
        let item = ByKey::new(Opaque(1.0), "key".to_string());
        assert_eq!(hash_of(&item), hash_of(&item.key));
    }

    #[test]
    fn hash_set_finds_items_by_key() {
        let mut set = HashSet::from([ByKey::new(Opaque(1.0), 1), ByKey::new(Opaque(2.0), 2)]);

        assert!(set.contains(&1));
        assert!(!set.contains(&3));
        assert_eq!(set.get(&2).map(|item| item.value), Some(Opaque(2.0)));
        assert_eq!(set.take(&2).map(|item| item.value), Some(Opaque(2.0)));
        assert!(set.remove(&1));
        assert!(set.is_empty());
    }

    #[test]
    fn btree_set_finds_items_by_key() {
        let set = BTreeSet::from([ByKey::new("b", 2), ByKey::new("a", 1), ByKey::new("c", 3)]);

        assert_eq!(set.get(&2).map(|item| item.value), Some("b"));
        let values: Vec<_> = set.range(2..).map(|item| item.value).collect();
        assert_eq!(values, ["b", "c"]);
    }

    #[test]
    fn insert_keeps_the_old_value_and_replace_updates_it() {
        let mut set = HashSet::new();
        assert!(set.insert(ByKey::new("old", 1)));

        assert!(!set.insert(ByKey::new("new", 1)));
        assert_eq!(set.get(&1).map(|item| item.value), Some("old"));

        let previous = set.replace(ByKey::new("new", 1));
        assert_eq!(previous.map(|item| item.value), Some("old"));
        assert_eq!(set.get(&1).map(|item| item.value), Some("new"));
    }

    #[test]
    fn binary_heap_pops_the_largest_key_first() {
        let mut heap = BinaryHeap::from([
            ByKey::new("low", 1),
            ByKey::new("high", 9),
            ByKey::new("mid", 5),
        ]);

        assert_eq!(heap.pop().map(|item| item.value), Some("high"));
        assert_eq!(heap.pop().map(|item| item.value), Some("mid"));
        assert_eq!(heap.pop().map(|item| item.value), Some("low"));
    }

    #[test]
    fn stable_sort_keeps_the_order_of_equal_keys() {
        let mut items = [ByKey::new("b1", 2), ByKey::new("a", 1), ByKey::new("b2", 2)];
        items.sort();

        assert_eq!(items.map(|item| item.value), ["a", "b1", "b2"]);
    }

    #[test]
    fn unit_key_skips_a_field_in_derived_impls() {
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        struct Task {
            priority: u32,
            action: ByKey<fn() -> u8, ()>, // Skipped
        }

        fn first() -> u8 {
            1
        }
        fn second() -> u8 {
            2
        }
        let task = |priority, action| Task {
            priority,
            action: ByKey::new(action, ()),
        };

        assert!(task(1, first) == task(1, second));
        assert!(task(1, second) < task(2, first));
        assert_eq!((task(1, second).action.value)(), 2);
    }
}
