# ပက်ကေ့ဂျ်နှင့် ကရိတ်များ (Packages and Crates)

Rust ပရောဂျက် စီမံခန့်ခွဲခြင်းတွင် ပက်ကေ့ဂျ် (Package) နှင့် ကရိတ် (Crate) သည် အခြေခံ အယူအဆများ ဖြစ်ပါသည်။ ဤအပိုင်းတွင် ၎င်းတို့၏ အဓိပ္ပာယ်နှင့် အသုံးပြုပုံကို လေ့လာပါမည်။

## ကရိတ် (Crate)

ကရိတ်သည် Rust ကုဒ်၏ အကြီးဆုံး အပိုင်း ဖြစ်ပါသည်။ ကရိတ် နှစ်မျိုး ရှိပါသည်။

1. **binary crate** - ကွန်ပျူတာမှ တိုက်ရိုက် လုပ်ဆောင်နိုင်သော ပရိုဂရမ်
2. **library crate** - အခြား ပရိုဂရမ်များမှ အသုံးပြုနိုင်သော ကုဒ် စုစည်းမှု

```rust
// binary crate တွင် main() လုပ်ဆောင်ချက် ပါဝင်ပါသည်
// src/main.rs သည် binary crate ၏ အမြစ် (root) ဖြစ်ပါသည်
fn main() {
    println!("binary crate မှ ကြိုဆိုပါသည်!");
}

// library crate တွင် main() မပါဝင်ပါ
// src/lib.rs သည် library crate ၏ အမြစ် (root) ဖြစ်ပါသည်
// ဤကုဒ်ကို အခြား ပရိုဂရမ်များမှ အသုံးပြုနိုင်ပါသည်
```

## ပက်ကေ့ဂျ် (Package)

ပက်ကေ့ဂျ်သည် *Cargo.toml* ဖိုင်ဖြင့် သတ်မှတ်ထားသော ကရိတ် တစ်ခု (သို့) တစ်ခုထက်ပိုသော အုပ်စု ဖြစ်ပါသည်။ ပက်ကေ့ဂျ်တွင် အောက်ပါ အချက်များ ပါဝင်ပါသည်။

- binary crate အများဆုံး တစ်ခု
- library crate အများဆုံး တစ်ခု
- အနည်းဆုံး ကရိတ် တစ်ခု ပါဝင်ရပါမည်

```toml
# Cargo.toml ဖိုင်၏ အကြောင်းအရာ
[package]
name = "my_project"        # ပက်ကေ့ဂျ် အမည်
version = "0.1.0"          # ဗားရှင်း
edition = "2021"            # Rust edition

[dependencies]              # အခြား ပက်ကေ့ဂျ်များ
rand = "0.8.5"              # rand ပက်ကေ့ဂျ်
```

## Cargo ဖြင့် ပက်ကေ့ဂျ် ဖန်တီးခြင်း

`cargo new` ဖြင့် ပက်ကေ့ဂျ် အသစ်တစ်ခု ဖန်တီးနိုင်ပါသည်။

```bash
# binary crate ပက်ကေ့ဂျ် ဖန်တီးခြင်း
cargo new my_binary_project

# library crate ပက်ကေ့ဂျ် ဖန်တီးခြင်း
cargo new my_library_project --lib
```

`cargo new my_binary_project` ကို လုပ်ဆောင်ပြီးနောက် အောက်ပါ ဖွဲ့စည်းပုံကို ရရှိပါမည်။

```
my_binary_project/
├── Cargo.toml          # ပက်ကေ့ဂျ် ဖွဲ့စည်းပုံ
└── src/
    └── main.rs         # binary crate ၏ အမြစ်
```

`cargo new my_library_project --lib` ကို လုပ်ဆောင်ပြီးနောက် အောက်ပါ ဖွဲ့စည်းပုံကို ရရှိပါမည်။

```
my_library_project/
├── Cargo.toml          # ပက်ကေ့ဂျ် ဖွဲ့စည်းပုံ
└── src/
    └── lib.rs          # library crate ၏ အမြစ်
```

## ပက်ကေ့ဂျ် နှစ်ခုပါသော ဖွဲ့စည်းပုံ

ပက်ကေ့ဂျ်တစ်ခုတွင် binary crate နှင့် library crate နှစ်ခုလုံး ပါဝင်နိုင်ပါသည်။

```
my_project/
├── Cargo.toml
└── src/
    ├── main.rs         # binary crate
    └── lib.rs          # library crate
```

ဤဖွဲ့စည်းပုံတွင် `main.rs` သည် binary crate ဖြစ်ပြီး `lib.rs` သည် library crate ဖြစ်ပါသည်။ နှစ်ခုလုံးကို တစ်ပြိုင်နက် အသုံးပြုနိုင်ပါသည်။

## လေ့ကျင့်ခန်း

1. `cargo new` ဖြင့် binary crate ပက်ကေ့ဂျ် တစ်ခု ဖန်တီးပြီး `main()` လုပ်ဆောင်ချက်တွင် မိမိ အမည်ကို ပုံနှိပ်ပါ။
2. `cargo new --lib` ဖြင့် library crate ပက်ကေ့ဂျ် တစ်ခု ဖန်တီးပြီး လုပ်ဆောင်ချက် တစ်ခု ရေးပါ။
3. ပက်ကေ့ဂျ်တစ်ခုတွင် binary နှင့် library crate နှစ်ခုလုံး ပါဝင်အောင် ဖန်တီးပါ။
