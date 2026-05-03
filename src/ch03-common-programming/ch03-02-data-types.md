# Data Types

Rust မှာ data type တိုင်းကို compile time မှာ သတ်မှတ်ပေးရပါတယ်။ Rust မှာ type နှစ်မျိုးရှိပါတယ် - **scalar** နှင့် **compound**။

## Scalar Types

Scalar type များသည် value တစ်ခုတည်းကို ကိုယ်စားပြုပါတယ်။

### Integer Types

ကိန်းပြည့်များအတွက် -

| Length | Signed | Unsigned |
|--------|--------|----------|
| 8-bit | `i8` | `u8` |
| 16-bit | `i16` | `u16` |
| 32-bit | `i32` | `u32` |
| 64-bit | `i64` | `u64` |
| 128-bit | `i128` | `u128` |
| arch | `isize` | `usize` |

```rust
fn main() {
    let a: i32 = 42;          // signed 32-bit integer
    let b: u32 = 100;         // unsigned 32-bit integer
    let c: i64 = -1_000_000;  // signed 64-bit integer (underscore ဖြင့် ဖတ်လွယ်အောင်)
    let d: u8 = 255;          // unsigned 8-bit (0-255)
    
    println!("a={}, b={}, c={}, d={}", a, b, c, d);
}
```

Integer literal ပုံစံများ -

```rust
fn main() {
    let decimal = 98_222;      // decimal
    let hex = 0xff;            // hexadecimal
    let octal = 0o77;          // octal
    let binary = 0b1111_0000;  // binary
    let byte = b'A';           // byte (u8 သာ)
    
    println!("decimal={}, hex={}, octal={}, binary={}, byte={}", 
             decimal, hex, octal, binary, byte);
}
```

### Floating-Point Types

ဒဿမကိန်းများအတွက် -

```rust
fn main() {
    let x = 2.0;      // f64 (default)
    let y: f32 = 3.0;  // f32
    
    println!("x={}, y={}", x, y);
}
```

### Boolean Type

```rust
fn main() {
    let t = true;
    let f: bool = false;
    
    println!("t={}, f={}", t, f);
}
```

### Character Type

```rust
fn main() {
    let c = 'z';
    let z = 'ℤ';
    let heart = '❤';
    let myanmar = 'မ';
    
    println!("c={}, z={}, heart={}, myanmar={}", c, z, heart, myanmar);
}
```

Rust ၏ `char` type သည် 4-byte Unicode scalar value ဖြစ်ပါတယ်။

## Compound Types

Compound type များသည် value များစွာကို စုစည်းထားပါတယ်။

### Tuple

Fixed length ရှိပြီး type အမျိုးမျိုး ထည့်လို့ရပါတယ် -

```rust
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    
    // Destructuring
    let (x, y, z) = tup;
    println!("The value of y is: {}", y);
    
    // Index ဖြင့် access လုပ်ခြင်း
    let five_hundred = tup.0;
    let six_point_four = tup.1;
    let one = tup.2;
    println!("x={}, y={}, z={}", five_hundred, six_point_four, one);
}
```

### Array

Fixed length ရှိပြီး type တူညီရပါတယ် -

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];
    
    let first = a[0];
    let second = a[1];
    println!("first={}, second={}", first, second);
    
    // Type နှင့် length သတ်မှတ်ခြင်း
    let b: [i32; 5] = [1, 2, 3, 4, 5];
    
    // Value တူညီသော array
    let c = [3; 5]; // [3, 3, 3, 3, 3]
    
    println!("b[0]={}, c[0]={}", b[0], c[0]);
}
```

## Type Annotation

Variable type ကို သတ်မှတ်ပေးခြင်း -

```rust
fn main() {
    let x: i32 = 5;
    let y: f64 = 3.14;
    let z: bool = true;
    let c: char = 'A';
    let s: &str = "Hello";
    
    println!("x={}, y={}, z={}, c={}, s={}", x, y, z, c, s);
}
```

## Type Inference

Rust compiler က type ကို အလိုအလျောက် ခန့်မှန်းပေးပါတယ် -

```rust
fn main() {
    let x = 5;          // i32 ဟု ခန့်မှန်းပါတယ်
    let y = 2.0;        // f64 ဟု ခန့်မှန်းပါတယ်
    let z = true;       // bool ဟု ခန့်မှန်းပါတယ်
    
    println!("x={}, y={}, z={}", x, y, z);
}
```

---

## လေ့ကျင့်ခန်း

1. Integer type အမျိုးမျိုးဖြင့် variables ဖန်တီးပါ
2. Tuple တစ်ခုဖန်တီးပြီး destructuring လုပ်ပါ
3. Array တစ်ခုဖန်တီးပြီး element များကို access လုပ်ပါ
4. Out-of-bounds array access ကြိုးစားကြည့်ပါ (ဘာဖြစ်မလဲ)

ဆက်လက်ဖတ်ရှုပါ → [Functions](ch03-03-functions.md)
