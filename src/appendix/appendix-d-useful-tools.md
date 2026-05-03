# Appendix D: အသုံးဝင်တဲ့ Tools များ

Rust development အတွက် အသုံးဝင်တဲ့ tools များ စာရင်းပါ။

## rustfmt - Code Formatting

```bash
# code format လုပ်ခြင်း
cargo fmt

# check ပဲလုပ်ခြင်း
cargo fmt -- --check
```

## clippy - Linting

```bash
# code ကို lint လုပ်ခြင်း
cargo clippy

# warning အားလုံးပြခြင်း
cargo clippy -- -W clippy::all
```

## rust-analyzer - IDE Support

- VS Code extension: `rust-lang.rust-analyzer`
- Neovim: `nvim-lspconfig` + `rust-analyzer`
- IntelliJ: `IntelliJ Rust` plugin

Features:
- Code completion
- Inline error messages
- Go to definition
- Find references
- Refactoring

## cargo-edit - Dependency Management

```bash
cargo install cargo-edit

# dependency ထည့်ခြင်း
cargo add serde --features derive
cargo add tokio --features full

# dependency ဖျက်ခြင်း
cargo remove serde

# version upgrade
cargo upgrade
```

## cargo-watch - Auto Rebuild

```bash
cargo install cargo-watch

# file ပြောင်းတိုင်း build လုပ်ပါ
cargo watch -x build

# test ပြေးပါ
cargo watch -x test

# run ပါ
cargo watch -x run
```

## cargo-expand - Macro Expansion

```bash
cargo install cargo-expand

# macro တွေ expand လုပ်ပြပါ
cargo expand
```

## flamegraph - Performance Profiling

```bash
cargo install flamegraph

# performance profile ဆွဲပါ
cargo flamegraph
```

## cargo-audit - Security Audit

```bash
cargo install cargo-audit

# dependency တွေကို security စစ်ဆေးပါ
cargo audit
```

## cargo-bloat - Binary Size

```bash
cargo install cargo-bloat

# binary size analysis
cargo bloat --release
```

## evcxr - Rust REPL

```bash
cargo install evcxr_repl

# interactive Rust shell
evcxr
>> 2 + 2
4
```

## Recommended VS Code Extensions

1. **rust-analyzer** - Language server
2. **Even Better TOML** - Cargo.toml support
3. **Error Lens** - Inline errors
4. **CodeLLDB** - Debugger
