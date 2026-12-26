# plato-tile-cache

LRU cache with TTL eviction for tiles - hit rate tracking, top hits, expiration

Part of the [PLATO framework](https://github.com/SuperInstance) - 72 crates for deterministic AI knowledge management.

## Tile Pipeline

This crate fits into the PLATO tile lifecycle:

`validate` -> `score` -> `store` -> `search` -> `rank` -> `prompt` -> `inference`

## Install

```toml
[dependencies]
plato-tile-cache = "0.1"
```

Zero external dependencies. Works with `cargo 1.75+`.

## Usage

```rust
use plato_tile_cache::TileCache;

let mut cache: TileCache<String> = TileCache::with_ttl(10, 5);
cache.insert("query", "answer".to_string());
assert_eq!(cache.get("query"), Some("answer".to_string()));
for _ in 0..6 {
    cache.tick();
}
assert_eq!(cache.get("query"), None);
```

Time is counted in ticks that you advance. A size of 0 stores nothing.

## Version history

- 0.1.1 (see crates.io): `new(0)` no longer loops for ever; `with_ttl` uses its argument; very large TTLs no longer overflow.
- 0.1.0: first release.

[GitHub](https://github.com/SuperInstance/plato-tile-cache)
