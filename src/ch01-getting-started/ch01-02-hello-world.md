# Hello, World!

ပထမဆုံး Rust program ကို ရေးကြည့်ပါစို့။ ရိုးရှင်းတဲ့ "Hello, World!" program ကနေ စတင်ပါမယ်။

## Project ဖန်တီးခြင်း

ပထမဆုံး project folder တစ်ခု ဖန်တီးပါ -

```bash
mkdir hello_world
cd hello_world
```

## Source File ဖန်တီးခြင်း

`main.rs` ဆိုတဲ့ file ကို ဖန်တီးပြီး အောက်ပါကုဒ်ကို ရေးပါ -

```rust
fn main() {
    println!("Hello, world!");
}
```

ဒီကုဒ်ကို ရှင်းပြပါမယ် -

- `fn main()` - main function ကို သတ်မှတ်ပေးပါတယ်။ Rust program တိုင်းမှာ main function ရှိရပါမယ်။
- `println!` - macro တစ်ခုဖြစ်ပြီး text ကို terminal မှာ print လုပ်ပေးပါတယ်။ `!` က macro ဖြစ်ကြောင်း ပြပါတယ်။
- `"Hello, world!"` - string literal ဖြစ်ပါတယ်။

## Compile နှင့် Run လုပ်ခြင်း

`rustc` compiler ဖြင့် compile လုပ်ပါ -

```bash
rustc main.rs
```

ဒါဆိုရင် `main` (Linux/macOS) သို့မဟုတ် `main.exe` (Windows) executable file ဖန်တီးပေးပါမယ်။

Run လုပ်ရန် -

```bash
./main
```

Output:

```
Hello, world!
```

## Rust Program ရဲ့ အစိတ်အပိုင်းများ

### main Function

```rust
fn main() {
}
```

- `fn` - function ကို ကြေညာပါတယ်
- `main` - function အမည်
- `()` - parameter မပါဟု ဆိုလိုပါတယ်
- `{}` - function body

### println! Macro

```rust
println!("Hello, world!");
```

- `println!` - print line macro
- `!` - macro ဖြစ်ကြောင်း ညွှန်ပြပါတယ်
- `("Hello, world!")` - argument
- `;` - statement အဆုံးသတ်

### String Formatting

```rust
fn main() {
    let name = "Myanmar";
    println!("Hello, {}!", name);
}
```

`{}` က placeholder အဖြစ် အလုပ်လုပ်ပြီး variable value ကို ထည့်ပေးပါတယ်။

## Multiple println!

```rust
fn main() {
    println!("Hello, world!");
    println!("I'm learning Rust!");
    println!("This is exciting!");
}
```

## Comments (မှတ်ချက်များ)

Rust မှာ comment ရေးနည်း -

```rust
// ဒါက single-line comment ဖြစ်ပါတယ်

/* ဒါက
   multi-line comment ဖြစ်ပါတယ် */
```

## Compilation Process

Rust ဟာ ahead-of-time (AOT) compiled language ဖြစ်ပါတယ်။ ဆိုလိုတာက source code ကို machine code အဖြစ် compile လုပ်ပြီးမှ run ပါတယ်။ ဒါကြောင့် -

- **အလွန်မြန်ပါတယ်** - runtime overhead မရှိပါ
- **ဘေးကင်းပါတယ်** - compile time မှာ error များကို ဖမ်းပေးပါတယ်

---

## လေ့ကျင့်ခန်း

1. "Hello, World!" program ကို ရေးပြီး compile နှင့် run လုပ်ပါ
2. သင့်နာမည်ကို print လုပ်ပါ (ဥပမာ - "Hello, Aung!")
3. `println!` ကို ၃ ကြိမ်သုံးပြီး စာကြောင်း ၃ ကြောင်း print လုပ်ပါ
4. Comment ရေးကြည့်ပါ

ဆက်လက်ဖတ်ရှုပါ → [Hello, Cargo!](ch01-03-hello-cargo.md)
