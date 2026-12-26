# by_key

`ByKey<T, K>` pairs a value with a key.
Equality, ordering and hashing use **only the key**.

- The value does not need `Eq`, `Ord` or `Hash`.
- `no_std`, no dependencies, no `unsafe` code.

## When to use it

- The value has no `Ord`, or its `Ord` is not the order you need.
- You want to choose the key each time you make an instance.
- The key is slow to compute, and you want to compute it only once.
- The value is large, and comparing it is slow.
- You want to **skip** a field in comparison and hashing (use the key `()`).

If you only need to sort a slice, `sort_by_key` or `sort_by_cached_key`
from the standard library is enough.

## Examples

### Priority queue

```rust
use by_key::ByKey;
use std::collections::BinaryHeap;

struct Job {
    name: &'static str,
}

let mut queue = BinaryHeap::new();
queue.push(ByKey::new(Job { name: "backup" }, 1));
queue.push(ByKey::new(Job { name: "deploy" }, 9));

// `BinaryHeap` returns the largest key first.
assert_eq!(queue.pop().unwrap().value.name, "deploy");
```

Use `core::cmp::Reverse` as the key to get the smallest key first.

### Find an item by its key

```rust
use by_key::ByKey;
use std::collections::HashSet;

let set = HashSet::from([ByKey::new("Alice", 1), ByKey::new("Bob", 2)]);
assert_eq!(set.get(&2).map(|user| user.value), Some("Bob"));
```

## Skip comparison with `ByKey<T, ()>`

**Use the key `()` to skip a field when comparing and hashing.**
The value is never compared, so `T` does not need `Eq`, `Ord` or `Hash`.

```rust
use by_key::ByKey;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Task {
    priority: u32,
    id: u32,
    action: ByKey<Box<dyn Fn()>, ()>, // Skipped
}
```

Note: all `ByKey<T, ()>` values are equal to each other.

## Things to know

### Equal keys mean equal items

Two items are equal when their keys are equal, even if the values differ.
Be careful with `assert_eq!` in tests: it does not check the value.

### `insert` keeps the old value

```rust
use by_key::ByKey;
use std::collections::HashSet;

let mut set = HashSet::new();
set.insert(ByKey::new("old", 1));

set.insert(ByKey::new("new", 1)); // Nothing changes.
assert_eq!(set.get(&1).unwrap().value, "old");

set.replace(ByKey::new("new", 1)); // The item is replaced.
assert_eq!(set.get(&1).unwrap().value, "new");
```

`BTreeSet` works the same way.

### The key is not updated for you

The key is stored when you create the item.
If you change `value`, update `key` yourself when needed.

### Memory

Storing the key needs extra memory.

## License

MIT OR Apache-2.0
