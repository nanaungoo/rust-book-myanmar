# Variables နှင့် Mutability

Rust မှာ variables များကို default အားဖြင့် immutable (ပြောင်းလဲမရသော) ဖြစ်ပါတယ်။ ဒါက Rust ၏ ဘေးကင်းလုံခြုံမှုစနစ်ရဲ့ အဓိကအစိတ်အပိုင်းဖြစ်ပါတယ်။

## Immutable Variables

```rust
fn main() {
    let x = 5;
    println!("The value of x is: {}", x);
    // x = 6; // Error! x ကို ပြောင်းလဲမရပါ
}
```

`let` keyword ဖြင့် variable ကို ကြေညာပြီး default အားဖြင့် immutable ဖြစ်ပါတယ်။

## Mutable Variables

Variable ကို ပြောင်းလဲချင်ရင် `mut` keyword ကို သုံးပါ -

```rust
fn main() {
    let mut x = 5;
    println!("The value of x is: {}", x);
    x = 6; // OK! mut သုံးထားလို့ ပြောင်းလဲလို့ရပါတယ်
    println!("The value of x is: {}", x);
}
```

## Shadowing

Variable အမည်တူကို ထပ်ကြေညာခြင်း (shadowing) လုပ်လို့ရပါတယ် -

```rust
fn main() {
    let x = 5;
    let x = x + 1;        // x ကို shadow လုပ်ပါတယ်
    let x = x * 2;        // ထပ် shadow လုပ်ပါတယ်
    println!("The value of x is: {}", x); // 12
}
```

Shadowing နှင့် mut ကွာခြားချက် -

- **Shadowing** - variable type ကို ပြောင်းလဲနိုင်ပါတယ်
- **mut** - value ကိုပဲ ပြောင်းလဲနိုင်ပါတယ်

```rust
fn main() {
    let spaces = "   ";           // &str type
    let spaces = spaces.len();    // usize type - shadowing ဖြင့် type ပြောင်းခြင်း
    println!("Spaces: {}", spaces);
}
```

## Constants

Constants များကို `const` keyword ဖြင့် ကြေညာပြီး အမြဲတမ်း immutable ဖြစ်ပါတယ် -

```rust
const MAX_POINTS: u32 = 100_000;

fn main() {
    println!("Max points: {}", MAX_POINTS);
}
```

- `const` keyword ကို `let` အစား သုံးပါ
- Type ကို အမြဲတမ်း သတ်မှတ်ပေးရပါမယ်
- `SCREAMING_SNAKE_CASE` ဖြင့် ရေးပါ
- Compile time တွင် value ကို သိရပါမယ်

## Naming Conventions

Rust မှာ variable naming convention -

- **Variables/functions** - `snake_case` (ဥပမာ: `my_variable`)
- **Constants** - `SCREAMING_SNAKE_CASE` (ဥပမာ: `MAX_POINTS`)
- **Types/structs** - `PascalCase` (ဥပမာ: `MyStruct`)

## Unused Variables

Unused variable များအတွက် compiler warning ကို ရှောင်ရှားရန် -

```rust
fn main() {
    let _x = 5; // underscore prefix သုံးပါ
    let y = 10;
    let _ = y;  // underscore သုံးပြီး value ကို ignore လုပ်ခြင်း
}
```

---

## လေ့ကျင့်ခန်း

1. Immutable variable တစ်ခု ဖန်တီးပြီး ပြောင်းလဲကြည့်ပါ (error ဖြစ်ပုံကို ကြည့်ပါ)
2. Mutable variable တစ်ခု ဖန်တီးပြီး ပြောင်းလဲပါ
3. Shadowing ဖြင့် variable type ပြောင်းကြည့်ပါ
4. Constant တစ်ခု ဖန်တီးပါ

ဆက်လက်ဖတ်ရှုပါ → [Data Types](ch03-02-data-types.md)
