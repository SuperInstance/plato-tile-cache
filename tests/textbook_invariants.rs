use plato_tile_cache::TileCache;
#[test]
fn expired_get_counts_neither_hit_nor_miss() {
    let mut c: TileCache<i32> = TileCache::with_ttl(4, 5);
    c.insert("a", 1);
    for _ in 0..6 {
        c.tick();
    }
    assert_eq!(c.get("a"), None);
    let s = c.stats();
    assert_eq!((s.gets, s.hits, s.misses, s.expired), (1, 0, 0, 1));
}
#[test]
fn ttl_boundary_and_zero_capacity() {
    let mut c: TileCache<i32> = TileCache::with_ttl(4, 5);
    c.insert("a", 1);
    for _ in 0..5 {
        c.tick();
    }
    assert_eq!(c.get("a"), Some(1)); // alive at exactly created+ttl
    let mut z: TileCache<i32> = TileCache::new(0);
    z.insert("a", 1);
    assert_eq!(z.len(), 0);
    assert_eq!(z.stats().inserts, 0);
}
#[test]
fn update_preserves_hits_resets_ttl() {
    let mut c: TileCache<i32> = TileCache::with_ttl(4, 5);
    c.insert("a", 1);
    assert_eq!(c.get("a"), Some(1));
    for _ in 0..5 {
        c.tick();
    }
    c.insert("a", 2);
    for _ in 0..5 {
        c.tick();
    }
    assert_eq!(c.get("a"), Some(2));
    assert_eq!(c.top_hits(1), vec![("a", 2)]);
}
