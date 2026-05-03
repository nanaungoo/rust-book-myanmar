# match ကြေညာချက်

`match` သည် Rust ၏ အစွမ်းထက်သော control flow construct ဖြစ်ပါတယ်။ Pattern matching ဖြင့် value ကို စစ်ဆေးပြီး code ကို execute လုပ်ပါတယ်။

## match Basics

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u32 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    let coin = Coin::Penny;
    println!("Value: {} cents", value_in_cents(coin));
}
```

## match with Option\<T\>

```rust
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    
    println!("six: {:?}", six);   // Some(6)
    println!("none: {:?}", none); // None
}
```

## Exhaustive Patterns

`match` သည် ဖြစ်နိုင်သမျှ case အားလုံးကို ဖုံးလွှမ်းရပါမယ် -

```rust
fn main() {
    let x: u8 = 5;
    
    match x {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        _ => println!("something else"), // _ က default case
    }
}
```

## match with Multiple Values

```rust
fn main() {
    let x = 1;
    
    match x {
        1 | 2 => println!("one or two"),
        3 => println!("three"),
        _ => println!("anything"),
    }
}
```

## match with Range

```rust
fn main() {
    let x = 5;
    
    match x {
        1..=5 => println!("one through five"),
        _ => println!("something else"),
    }
}
```

## match with Destructuring

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };
    
    match p {
        Point { x, y: 0 } => println!("On the x axis at {}", x),
        Point { x: 0, y } => println!("On the y axis at {}", y),
        Point { x, y } => println!("On neither axis: ({}, {})", x, y),
    }
}
```

## match ဖြင့် Reference ကိုင်တွယ်ခြင်း

```rust
fn main() {
    let reference = &4;
    
    match reference {
        &val => println!("Got a value via destructuring: {:?}", val),
    }
    
    match *reference {
        val => println!("Got a value via dereferencing: {:?}", val),
    }
}
```

---

## လေ့ကျင့်ခန်း

1. `match` ဖြင့် day of week ကို print လုပ်ပါ
2. `Option<i32>` ကို `match` ဖြင့် ကိုင်တွယ်ပါ
3. `_` pattern ကို သုံးပါ
4. Range pattern ကို စမ်းကြည့်ပါ

ဆက်လက်ဖတ်ရှုပါ → [if let](ch06-03-if-let.md)
