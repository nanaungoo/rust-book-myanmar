# Comments

Comments များသည် code ကို ရှင်းလင်းဖော်ပြရန် အသုံးပြုပါတယ်။ Compiler က comments များကို လျစ်လျူရှုပါတယ်။

## Single-Line Comments

```rust
fn main() {
    // ဒါက single-line comment ဖြစ်ပါတယ်
    let x = 5; // inline comment
    println!("x = {}", x);
}
```

## Multi-Line Comments

```rust
fn main() {
    /* ဒါက multi-line comment ဖြစ်ပါတယ်
       စာကြောင်းများစွာ ရေးလို့ရပါတယ် */
    let x = 5;
    println!("x = {}", x);
}
```

## Documentation Comments

Rust မှာ documentation comments အထူးရှိပါတယ် -

### `///` - Outer Documentation

```rust
/// ဒီ function က ကိန်း ၂ ခုကို ပေါင်းပေးပါတယ်
///
/// # Arguments
///
/// * `x` - ပထမကိန်း
/// * `y` - ဒုတိယကိန်း
///
/// # Examples
///
/// ```
/// let result = add(5, 10);
/// assert_eq!(result, 15);
/// ```
fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn main() {
    let result = add(5, 10);
    println!("Sum: {}", result);
}
```

### `//!` - Inner Documentation

```rust
//! ဒီ module က calculator functions များ ပါဝင်ပါတယ်

/// ပေါင်းခြင်း function
pub fn add(x: i32, y: i32) -> i32 {
    x + y
}

/// နှုတ်ခြင်း function
pub fn subtract(x: i32, y: i32) -> i32 {
    x - y
}
```

## Comment ရေးခြင်း အကြံပြုချက်များ

1. **ဘာကြောင့် (Why) ရေးပါ** - ဘာလုပ်တာလဲ (What) မဟုတ်ပါ
2. **ရှင်းလင်းပါ** - တိတိကျကျ ရေးပါ
3. **အပေါ်မှာ ရေးပါ** - comment ကို code ရှေ့မှာ ထားပါ
4. **ရိုးရှင်းပါ** - မလိုအပ်ဘဲ မရေးပါ

```rust
fn main() {
    // ❌ မကောင်းတဲ့ comment
    let x = 5; // x ကို 5 သတ်မှတ်ပါ
    
    // ✅ ကောင်းတဲ့ comment
    // အမြင့်ဆုံး retry အရေအတွက်ကို သတ်မှတ်ပါ (API rate limit ကြောင့်)
    let max_retries = 5;
    
    println!("x={}, max_retries={}", x, max_retries);
}
```

## TODO Comments

```rust
fn main() {
    // TODO: error handling ထည့်ရန်
    // FIXME: bug ပြင်ရန်
    // HACK: ယာယီဖြေရှင်းချက်
    // NOTE: မှတ်သားချက်
    
    println!("Hello!");
}
```

## Example with Comments

```rust
// User authentication module
// JWT token ကို အသုံးပြုပြီး authentication လုပ်ပါတယ်

/// User ကို authenticate လုပ်ပေးပါတယ်
///
/// Token မှန်ကန်ပါက User data ကို ပြန်ပေးပါတယ်
/// Token မမှန်ပါက None ကို ပြန်ပေးပါတယ်
fn authenticate(token: &str) -> Option<String> {
    if token == "valid_token" {
        Some(String::from("Aung"))
    } else {
        None
    }
}

fn main() {
    // Authentication စစ်ဆေးခြင်း
    match authenticate("valid_token") {
        Some(name) => println!("Welcome, {}!", name),
        None => println!("Invalid token!"),
    }
}
```

---

## လေ့ကျင့်ခန်း

1. Single-line comment ရေးကြည့်ပါ
2. Multi-line comment ရေးကြည့်ပါ
3. Documentation comment ရေးပြီး `cargo doc` run ကြည့်ပါ
4. Function တစ်ခုအတွက် documentation comment ရေးပါ

ဆက်လက်ဖတ်ရှုပါ → [Control Flow](ch03-05-control-flow.md)
