# Rust ထည့်သွင်းခြင်း (Installation)

Rust ကို ထည့်သွင်းရန် အကောင်းဆုံးနည်းလမ်းမှာ `rustup` ကို အသုံးပြုခြင်းဖြစ်ပါတယ်။ `rustup` သည် Rust version manager ဖြစ်ပြီး Rust toolchain ကို install, update, manage လုပ်ပေးပါတယ်။

## Linux သို့မဟုတ် macOS တွင် ထည့်သွင်းခြင်း

Terminal ကိုဖွင့်ပြီး အောက်ပါ command ကို run ပါ -

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

ဒီ command က Rust installer ကို download လုပ်ပြီး run ပေးပါမယ်။ Installation prompt တွင် `1) Proceed with standard installation` ကို ရွေးချယ်ပါ။

ထည့်သွင်းပြီးပါက PATH ကို configure လုပ်ရန် -

```bash
source $HOME/.cargo/env
```

## Windows တွင် ထည့်သွင်းခြင်း

Windows တွင် [https://rustup.rs](https://rustup.rs) သို့ သွားပြီး `rustup-init.exe` ကို download လုပ်ပါ။

Visual Studio C++ Build Tools လိုအပ်ပါတယ်။ မထည့်သွင်းရသေးပါက installer က ညွှန်ပေးပါမယ်။

## ထည့်သွင်းခြင်းကို စစ်ဆေးခြင်း

ထည့်သွင်းပြီးပါက Terminal ကို restart လုပ်ပြီး အောက်ပါ command ဖြင့် စစ်ဆေးပါ -

```bash
rustc --version
```

Output ပုံစံ -

```
rustc 1.75.0 (82e1608df 2023-12-21)
```

ဒါဆိုရင် Rust ထည့်သွင်းပြီးပါပြီ!

## Updating နှင့် Uninstalling

Rust ကို update လုပ်ရန် -

```bash
rustup update
```

Uninstall လုပ်ရန် -

```bash
rustup self uninstall
```

## Documentation

Rust documentation ကို local မှာ ဖတ်ချင်ရင် -

```bash
rustup doc
```

ဒီ command က Rust documentation ကို browser မှာ ဖွင့်ပေးပါမယ်။

## အခက်အခဲရှိပါက

ထည့်သွင်းရာမှာ ပြဿနာရှိပါက -

- **Linux** - `build-essential` package ထည့်သွင်းပါ (`sudo apt install build-essential`)
- **macOS** - Xcode Command Line Tools ထည့်သွင်းပါ (`xcode-select --install`)
- **Windows** - Visual Studio C++ Build Tools ထည့်သွင်းပါ

---

## လေ့ကျင့်ခန်း

1. Rust ကို သင့် computer မှာ ထည့်သွင်းပါ
2. `rustc --version` run ပြီး output ကို စစ်ဆေးပါ
3. `rustup doc` run ပြီး documentation ကို ကြည့်ပါ

ဆက်လက်ဖတ်ရှုပါ → [Hello, World!](ch01-02-hello-world.md)
