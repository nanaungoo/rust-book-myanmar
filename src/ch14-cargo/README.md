# အခန်း ၁၄ - Cargo အသေးစိတ်

## Cargo ဆိုတာ ဘာလဲ?

Cargo က Rust ရဲ့ build system နှင့် package manager ဖြစ်ပါတယ်။ ကုဒ်ရေးခြင်း၊ dependency စီမံခြင်း၊ build လုပ်ခြင်း၊ test စစ်ဆေးခြင်းနှင့် publish လုပ်ခြင်းတို့ကို ကိုင်တွယ်ပေးပါတယ်။

## Cargo.toml ဖိုင်

Cargo.toml က project ရဲ့ configuration ဖိုင် ဖြစ်ပါတယ်။

```toml
# Cargo.toml ဥပမာ
[package]
name = "my_rust_project"        # project အမည်
version = "0.1.0"                # version နံပါတ်
edition = "2021"                 # Rust edition
authors = ["Your Name <email@example.com>"]
description = "Rust Myanmar learning project"
license = "MIT"

[dependencies]
serde = "1.0"                    # serialization library
tokio = { version = "1", features = ["full"] }  # async runtime

[dev-dependencies]
criterion = "0.5"                # benchmarking library

[build-dependencies]
cc = "1.0"                       # C compiler wrapper
```

## Cargo Command များ

### Project ဖန်တီးခြင်း

```bash
# binary project ဖန်တီးခြင်း
cargo new my_project
cargo new my_project --bin        # binary (default)

# library project ဖန်တီးခြင်း
cargo new my_library --lib
```

### Build လုပ်ခြင်း

```bash
# debug build (default)
cargo build

# release build (optimized)
cargo build --release

# specific target
cargo build --target x86_64-unknown-linux-gnu
```

### Run လုပ်ခြင်း

```bash
# ပုံမှန် run
cargo run

# argument များ ပို့ခြင်း
cargo run -- arg1 arg2

# release mode ဖြင့် run
cargo run --release
```

### Test စစ်ဆေးခြင်း

```bash
# test အားလုံး run
cargo test

# specific test
cargo test test_name

# test output ပြခြင်း
cargo test -- --nocapture

# integration test
cargo test --test integration_test
```

### Documentation

```bash
# documentation ဖန်တီးခြင်း
cargo doc

# documentation ဖွင့်ကြည့်ခြင်း
cargo doc --open
```

## Workspace - Multi-package Project

```toml
# root Cargo.toml
[workspace]
members = [
    "my_app",
    "my_library",
    "my_utils",
]

[workspace.dependencies]
serde = "1.0"
tokio = { version = "1", features = ["full"] }
```

```toml
# my_app/Cargo.toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2021"

[dependencies]
my_library = { path = "../my_library" }
serde.workspace = true  # workspace dependency သုံးခြင်း
```

## Feature Flags

```toml
# Cargo.toml
[features]
default = ["json"]              # default feature
json = ["serde", "serde_json"] # json support
xml = ["quick-xml"]             # xml support
full = ["json", "xml"]          # အားလုံး

[dependencies]
serde = { version = "1.0", optional = true }
serde_json = { version = "1.0", optional = true }
quick-xml = { version = "0.31", optional = true }
```

```rust
// feature flag သုံးခြင်း
#[cfg(feature = "json")]
pub mod json_support {
    // JSON ပါဝင်တဲ့အခါသာ compile ဖြစ်မယ်
}
```

```bash
# specific feature ဖြင့် build
cargo build --features "json,xml"
cargo build --no-default-features
```

## Crate Publish လုပ်ခြင်း

### ပြင်ဆင်ရမည့်အရာများ

```toml
# Cargo.toml - publish မတိုင်မီ ပြည့်စုံအောင် ဖြည့်ရန်
[package]
name = "my_awesome_crate"
version = "0.1.0"
edition = "2021"
authors = ["Your Name <email@example.com>"]
description = "A short description of what this crate does"
license = "MIT OR Apache-2.0"
repository = "https://github.com/username/my_awesome_crate"
homepage = "https://github.com/username/my_awesome_crate"
documentation = "https://docs.rs/my_awesome_crate"
readme = "README.md"
keywords = ["tool", "utility", "rust"]
categories = ["command-line-utilities"]
```

### Publish Steps

```bash
# 1. crates.io account ဖန်တီးပြီး token ယူ
cargo login your_api_token

# 2. package ကို စစ်ဆေး
cargo package --list

# 3. dry run
cargo publish --dry-run

# 4. publish လုပ်
cargo publish
```

## Build Script (build.rs)

```rust
// build.rs - build မတိုင်မီ run ဖြစ်တဲ့ script
fn main() {
    // C library ချိတ်ဆက်ခြင်း
    println!("cargo:rustc-link-lib=static=mylib");
    println!("cargo:rustc-link-search=native=./lib");

    // Environment variable သတ်မှတ်ခြင်း
    println!("cargo:rustc-env=MY_VAR=hello");
}
```

## Custom Commands

```bash
# cargo alias သတ်မှတ်ခြင်း (~/.cargo/config.toml)
[alias]
xt = "test"
xb = "build"
xc = "clippy"
xfmt = "fmt --all"
```

## Dependency စီမံခြင်း

```toml
[dependencies]
# version သတ်မှတ်ပုံ အမျိုးမျိုး
serde = "1.0"                          # ^1.0 (semver)
serde = "=1.0.200"                     # exact version
serde = ">=1.0, <2.0"                  # range
serde = { git = "https://github.com/..." }  # git repo
serde = { path = "../serde" }          # local path

# optional dependency
serde = { version = "1.0", optional = true }

# platform-specific
[target.'cfg(windows)'.dependencies]
winapi = "0.3"

[target.'cfg(unix)'.dependencies]
nix = "0.27"
```

## Cargo.lock

```bash
# lock file update
cargo update

# specific package update
cargo update -p serde

# lock file ပြန် restore
cargo generate-lockfile
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - Library Crate ဖန်တီးခြင်း
```bash
# library crate တစ်ခု ဖန်တီးပြီး
# utility function အနည်းငယ် ရေးပါ
# doc comment ရေးပြီး cargo doc ဖြင့် စစ်ဆေးပါ
```

### လေ့ကျင့်ခန်း ၂ - Feature Flag သုံးခြင်း
```rust
// feature flag တွေ သတ်မှတ်ပြီး
// feature အလိုက် code ခွဲခြားပါ
```

### လေ့ကျင့်ခန်း ၃ - Workspace ဖန်တီးခြင်း
```bash
# workspace တစ်ခု ဖန်တီးပြီး
# binary နှင့် library package နှစ်ခု ပါဝင်အောင် လုပ်ပါ
```

## အကျဉ်းချုပ်

- Cargo က Rust ရဲ့ build system နှင့် package manager ဖြစ်ပါတယ်
- `Cargo.toml` က project ရဲ့ configuration ဖြစ်ပြီး dependency တွေ သတ်မှတ်ပါတယ်
- Feature flags တွေနဲ့ optional functionality ထည့်နိုင်ပါတယ်
- Workspace ဖြင့် multi-package project စီမံနိုင်ပါတယ်
- `cargo publish` ဖြင့် crates.io မှာ publish လုပ်နိုင်ပါတယ်
- Build script (build.rs) ဖြင့် compile မတိုင်မီ code run နိုင်ပါတယ်
