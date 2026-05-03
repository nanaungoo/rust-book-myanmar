# Hello, Cargo!

Cargo သည် Rust ၏ build system နှင့် package manager ဖြစ်ပါတယ်။ Real-world Rust project တိုင်းမှာ Cargo ကို အသုံးပြုပါတယ်။

## Cargo ဆိုတာဘာလဲ?

Cargo က အောက်ပါအလုပ်များကို လုပ်ဆောင်ပေးပါတယ် -

- **Code ကို build လုပ်ပေးခြင်း** - compile, link
- **Dependencies ကို download လုပ်ပေးခြင်း** - crates.io မှ packages များ
- **Project ကို စီမံခန့်ခွဲပေးခြင်း** - folder structure, metadata

## Cargo ဖြင့် Project ဖန်တီးခြင်း

```bash
cargo new hello_cargo
cd hello_cargo
```

ဒီ command က အောက်ပါ structure ကို ဖန်တီးပေးပါတယ် -

```
hello_cargo/
├── Cargo.toml
└── src/
    └── main.rs
```

### Cargo.toml

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- `[package]` - project metadata
- `name` - project အမည်
- `version` - version number
- `edition` - Rust edition (2021 သည် နောက်ဆုံးဖြစ်ပါတယ်)
- `[dependencies]` - external packages

### src/main.rs

```rust
fn main() {
    println!("Hello, world!");
}
```

## Build လုပ်ခြင်း

```bash
cargo build
```

ဒီ command က `target/debug/` folder ထဲမှာ executable file ကို ဖန်တီးပေးပါတယ်။

## Run လုပ်ခြင်း

```bash
cargo run
```

ဒီ command က compile လုပ်ပြီး run ပေးပါတယ်။ Development အတွက် ဒီ command ကို အသုံးများပါတယ်။

## စစ်ဆေးခြင်း (Check)

```bash
cargo check
```

ဒီ command က code ကို compile လုပ်ပေမယ့် executable file မဖန်တီးပါ။ Code မှာ error ရှိမရှိ မြန်မြန်စစ်ချင်တဲ့အခါ အသုံးဝင်ပါတယ်။

## Build လုပ်ထားသော Code ကို Run ခြင်း

```bash
./target/debug/hello_cargo
```

## Release Build

Production အတွက် -

```bash
cargo build --release
```

ဒီ command က `target/release/` folder ထဲမှာ optimized executable ကို ဖန်တီးပေးပါတယ်။ Performance ပိုကောင်းပေမယ့် compile time ပိုကြာပါတယ်။

## Cargo.lock

`Cargo.lock` file က dependencies ၏ exact versions ကို မှတ်တမ်းတင်ထားပါတယ်။ ဒီ file ကို version control (git) ထဲမှာ ထည့်ထားသင့်ပါတယ်။

## အကျဉ်းချုပ်

| Command | လုပ်ဆောင်ချက် |
|---------|-----------------|
| `cargo new` | Project အသစ်ဖန်တီးခြင်း |
| `cargo build` | Compile လုပ်ခြင်း |
| `cargo run` | Compile နှင့် Run |
| `cargo check` | Error စစ်ဆေးခြင်း |
| `cargo build --release` | Optimized build |

---

## လေ့ကျင့်ခန်း

1. `cargo new my_project` ဖြင့် project အသစ်ဖန်တီးပါ
2. `src/main.rs` ကို ပြင်ဆင်ပြီး `cargo run` လုပ်ပါ
3. `cargo check` နှင့် `cargo build` ကြားက ကွာခြားချက်ကို စမ်းကြည့်ပါ
4. `Cargo.toml` ကို ဖတ်ကြည့်ပါ
