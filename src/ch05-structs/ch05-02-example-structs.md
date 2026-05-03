# Struct ဥပမာများ

ဒီအခန်းမှာ struct များကို လက်တွေ့ အသုံးချပုံကို လေ့လာပါမယ်။

## အကွက်ဧရိယာ တွက်ခြင်း

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    
    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
```

## Debug Trait

Struct ကို print လုပ်ချင်ရင် `#[derive(Debug)]` ကို သုံးပါ -

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    
    println!("rect1 is {:?}", rect1);   // Debug format
    println!("rect1 is {:#?}", rect1);  // Pretty print
}
```

## dbg! Macro

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale), // debug output ပြပြီး value ကို return ပေးပါတယ်
        height: 50,
    };
    
    dbg!(&rect1);
}
```

---

## လေ့ကျင့်ခန်း

1. `Rectangle` struct ဖန်တီးပြီး perimeter တွက်ပါ
2. `#[derive(Debug)]` ဖြင့် struct ကို print လုပ်ပါ
3. `dbg!` macro ကို စမ်းကြည့်ပါ

ဆက်လက်ဖတ်ရှုပါ → [Method Syntax](ch05-03-method-syntax.md)
