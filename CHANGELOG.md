# Changelog

## 0.1.1

Release date: see crates.io.

### Fixed
- `new(0)` then `insert` looped for ever.
- `with_ttl` ignored its argument.
- A very large TTL overflowed.
