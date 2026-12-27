# plato-tile-cache

A bounded in-memory cache keyed by string, with least-recently-used
eviction, per-entry TTL in caller-advanced ticks, and hit/miss
statistics. Values are cloned on the way out; the cache owns its copies.

```toml
[dependencies]
plato-tile-cache = "0.1.2"
```

## Why it exists

Tile search results are recomputed often and change slowly: cache them,
bound the memory, and expire them. This crate is that cache with no
dependencies and no clock — time is a tick counter the caller advances,
so expiry behaviour is deterministic and testable. It is not a
distributed cache, has no persistence, no byte-size accounting, and no
thread safety (`&mut` access). Earlier documentation implied a PLATO
framework of "72 crates"; that count was stale and is removed.

## Theory

State: a `HashMap<String, CacheEntry<V>>`, an order vector with the
most-recently-used key at the front, a tick counter starting at 0, and
statistics. Rules, each pinned in `tests/textbook_invariants.rs`:

- Capacity: inserting a new key into a full cache evicts the
  least-recently-used entry first; `len <= max_size` always.
  `max_size = 0` stores nothing and does not even count the insert.
- Recency: `get` hits and `insert` (new or update) promote the key to
  most-recent. Updating an existing key replaces value and TTL and
  resets its creation tick, but preserves its hit count.
- TTL: an entry created at tick `c` with TTL `t` is expired when
  `now - c > t` — alive at exactly `c + t`, dead at `c + t + 1`. TTL
  runs from creation/update, *not* from last access: reading an entry
  does not extend its life. Default TTL is 100 ticks.
- Expiry is lazy: `get` on an expired entry removes it and returns
  `None`; `expire_all()` sweeps. An expired `get` counts in `gets` and
  `expired` but in neither `hits` nor `misses`, so
  `hits + misses <= gets` and `hit_rate = hits / gets` is dragged down
  by expirations.
- `clear()` empties entries but keeps statistics and the tick counter.

Costs: `get`/`insert`/`remove` are O(n) in cache size because recency
is a `Vec` (promote/insert-at-front shifts); this is a small-cache
design, not a concurrent hash-table LRU. `top_hits(n)` sorts by hit
count; ties are in arbitrary hash order.

## Worked example

Capacity 3: insert a, b, c; read a (promoting it); insert d — b, now
least recent, is evicted, not a.

```rust
use plato_tile_cache::TileCache;

let mut c: TileCache<i32> = TileCache::with_ttl(3, 10);
c.insert("a", 1);
c.insert("b", 2);
c.insert("c", 3);
assert_eq!(c.get("a"), Some(1)); // promote a
c.insert("d", 4); // evicts b
assert_eq!(c.get("b"), None);
assert_eq!(c.lru_order(), vec!["d", "a", "c"]);
for _ in 0..11 { c.tick(); }
assert_eq!(c.get("a"), None); // TTL 10 from creation, reads don't extend
assert_eq!(c.stats().expired, 1);
```

## API guide

`TileCache::new(max_size)` (TTL 100) / `with_ttl(max_size, ttl)`;
`insert(key, value)`, `insert_with_ttl(key, value, ttl)`;
`get(key) -> Option<V>` (clones); `remove(key) -> bool`; `clear()`;
`len()`, `is_empty()`; `tick()`, `current_tick()`; `expire_all() ->
usize`; `hit_rate()`, `stats() -> &CacheStats` (`gets`, `hits`,
`misses`, `evictions`, `expired`, `inserts`); `top_hits(n)`,
`lru_order()`. No `Result`, no panics on missing keys.

## Honest limitations

- O(n) recency operations; unsuitable for large caches.
- TTL is in caller ticks, not wall time, and does not refresh on read.
- No size accounting in bytes; one huge value counts as one entry.
- Single-threaded `&mut` access; no interior locking.
- Statistics survive `clear()` (documented above, easy to misread).

## Not this? Look next

- Need the tile type and lifecycle stages being cached? Use
  [plato-tile-core](https://github.com/SuperInstance/plato-tile-core).
- Need duplicate detection before caching? Use
  [plato-tile-dedup](https://github.com/SuperInstance/plato-tile-dedup).
- Need a production concurrent cache? Use a dedicated cache crate;
  this one trades asymptotics for zero dependencies.

## Goes with

Recipe: `search` in plato-tile-core → cache the ranked result here
under the query string → serve hits until TTL → re-search on miss.
Companions: [plato-tile-core](https://github.com/SuperInstance/plato-tile-core)
(produces results), [plato-tile-priority](https://github.com/SuperInstance/plato-tile-priority)
(orders work that misses). Handoff types: `&str` keys, cloned `V`
values, `u64` ticks.

## Help improve / expand

- Replace the order `Vec` with a linked structure behind the same API;
  invariant: identical eviction order on the existing tests.
- Add `get` variant that refreshes TTL, named distinctly; done when a
  test shows the two TTL semantics side by side.
- An insert sequence where `len > max_size`, or a non-LRU eviction,
  falsifies the theory — submit it.

## References

- Denning, P. J. (1968). The working set model for program behavior.
  *Commun. ACM* 11(5). (Recency as a predictor of reuse.)

MIT. Zero dependencies.
