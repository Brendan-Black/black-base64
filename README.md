# black-base64

Base64 and base64url with **no dependencies**, on bytes. Works on any platform; a sibling of
[black-serde](https://github.com/Brendan-Black/black-serde). Written from RFC 4648.

| Function | What it does |
| --- | --- |
| `encode` | The standard alphabet of section 4, padded |
| `encode_url` | The URL and filename safe alphabet of section 5, unpadded |
| `decode` | The standard alphabet only, as strictly as its `Decoding` says |

`Decoding::STRICT` accepts padded base64 and nothing else. Each of its three fields relaxes one thing: `whitespace`
(skip ASCII whitespace), `padding` (the `=` may be left out) and `stray_bits` (ignore nonzero bits that no byte uses,
as in `Zh==`).

Both encoders allocate the exact final length once, never reallocate and make no other heap copy, so a caller that
encodes a secret need only wipe the `Vec` it gets. `decode` makes no such promise.

```rust
use black_base64::{Decoding, decode, encode};

assert_eq!(encode(b"hello"), b"aGVsbG8=");
assert_eq!(decode(b"aGVsbG8=", Decoding::STRICT), Some(b"hello".to_vec()));
```

## Tests

`cargo test` runs everywhere. The expected values are those of the RFC and of coreutils.

## License

MIT. See [LICENSE](LICENSE).
