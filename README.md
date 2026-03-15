
# Jsonite

![rustc](https://img.shields.io/badge/rustc-1.94.0-blue.svg)
![CI](https://github.com/Jozefpodlecki/jsonite/actions/workflows/ci.yml/badge.svg)
![Release](https://img.shields.io/github/v/release/Jozefpodlecki/jsonite?label=latest%20release&color=brightgreen)

Jsonite is a streaming JSON parser for Rust, focused on **array deserialization**.
Perfect for reading large JSON arrays without loading the entire file into memory.


## Installation 🚀

```toml
jsonite = { git = "https://github.com/Jozefpodlecki/jsonite" }
```

## Quick Start ⚡

```rust
use jsonite::*;
let json = r#"       [  "abc",  "ab", "a"   ]"#;
let reader = BufReader::new(json.as_bytes());
let mut stream = ArrayStream::<_, JsonString, Checked>::from_reader(reader).unwrap();

for row in stream {
    let record = row.unwrap();
    println!("{record:?}");
}
```