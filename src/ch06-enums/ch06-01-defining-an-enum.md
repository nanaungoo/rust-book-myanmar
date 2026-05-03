# Enum များ သတ်မှတ်ခြင်း

Enum (enumeration) သည် value တစ်ခုသည် ဖြစ်နိုင်သော variant များထဲမှ တစ်ခုဖြစ်ကြောင်း သတ်မှတ်ပေးပါတယ်။

## Simple Enum

```rust
enum IpAddrKind {
    V4,
    V6,
}

fn main() {
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    
    route(four);
    route(six);
}

fn route(ip_kind: IpAddrKind) {
    // ...
}
```

## Data ပါသော Enum

```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main() {
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
}
```

## အမျိုမျိုသော Data Types

```rust
enum Message {
    Quit,                       // data မပါ
    Move { x: i32, y: i32 },   // named fields
    Write(String),              // single String
    ChangeColor(i32, i32, i32), // three i32
}

fn main() {
    let msg1 = Message::Quit;
    let msg2 = Message::Move { x: 10, y: 20 };
    let msg3 = Message::Write(String::from("hello"));
    let msg4 = ChangeColor(0, 160, 255);
}
```

## Method များ

```rust
enum Message {
    Quit,
    Write(String),
}

impl Message {
    fn call(&self) {
        // method body
    }
}

fn main() {
    let m = Message::Write(String::from("hello"));
    m.call();
}
```

## Option\<T\>

Rust မှာ null မရှိပါ။ အစား `Option<T>` ကို အသုံးပြုပါတယ် -

```rust
fn main() {
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;
    
    println!("{:?}", some_number);
    println!("{:?}", some_string);
    println!("{:?}", absent_number);
}
```

`Option<T>` က -

```rust
enum Option<T> {
    Some(T),
    None,
}
```

---

## လေ့ကျင့်ခန်း

1. `Color` enum ဖန်တီးပါ (Red, Green, Blue, Custom)
2. Data ပါသော enum ဖန်တီးပါ
3. `Option<T>` ကို အသုံးပြုကြည့်ပါ

ဆက်လက်ဖတ်ရှုပါ → [match ကြေညာချက်](ch06-02-match.md)
