# Slices

Slice သည် data collection ရဲ့ အပိုင်းတစ်ခုကို reference လုပ်ပေးပါတယ်။ Ownership မယူဘဲ data ရဲ့ contiguous sequence ကို ကိုးကားပြပါတယ်။

## String Slice

```rust
fn main() {
    let s = String::from("hello world");
    
    let hello = &s[0..5];   // "hello"
    let world = &s[6..11];  // "world"
    
    println!("{} {}", hello, world);
}
```

### Range Syntax

```rust
fn main() {
    let s = String::from("hello");
    
    let slice1 = &s[0..2];  // "he"
    let slice2 = &s[..2];   // "he" (0 ကနေ)
    let slice3 = &s[3..];   // "lo" (3 ကနေ အဆုံးထိ)
    let slice4 = &s[..];    // "hello" (အကုန်)
    
    println!("{}, {}, {}, {}", slice1, slice2, slice3, slice4);
}
```

## Function Parameter အဖြစ် Slice

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}

fn main() {
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("First word: {}", word);
}
```

## Array Slices

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3]; // [2, 3]
    
    println!("Slice: {:?}", slice);
}
```

## Slice သည် Immutable Reference

```rust
fn main() {
    let mut s = String::from("hello world");
    let word = &s[..5]; // immutable reference
    // s.clear(); // Error! immutable reference ရှိနေလို့
    println!("First word: {}", word);
}
```

## Practical Example

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("Longest: {}", result);
    }
}
```

---

## လေ့ကျင့်ခန်း

1. String slice ဖန်တီးပါ
2. စာကြောင်းတစ်ကြောင်းရဲ့ ပထမဆုံးစာလုံးကို ပြန်ပေးတဲ့ function ရေးပါ
3. Array slice ဖန်တီးပါ
4. Slice ဖြင့် word count function ရေးပါ
