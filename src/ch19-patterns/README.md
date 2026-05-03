# အခန်း ၁၉: Pattern များ (Pattern Matching)

**ပုံစံ (Pattern)** ဆိုတာ Rust ရဲ့ အင်အားကြီး feature တစ်ခုပါ။ Data ရဲ့ ပုံစံကို ကိုက်ညီအောင် code ရေးနိုင်ပါတယ်။

## Pattern သုံးနိုင်တဲ့နေရာများ

### match Expression

```rust
match value {
    1 => println!("တစ်"),
    2 | 3 => println!("နှစ် သို့ သုံး"),
    4..=10 => println!("လေးမှ ဆယ်"),
    _ => println!("အခြား"),
}
```

### if let

```rust
let config_max = Some(3u8);
if let Some(max) = config_max {
    println!("အများဆုံး: {}", max);
}
```

### while let

```rust
let mut stack = Vec::new();
stack.push(1);
stack.push(2);
stack.push(3);

while let Some(top) = stack.pop() {
    println!("{}", top);
}
```

### let-else

```rust
fn get_count(item: &str) -> Option<u32> {
    if item == "apple" { Some(5) } else { None }
}

let Some(count) = get_count("apple") else {
    println!("ရှာမတွေ့ပါ");
    return;
};
println!("အရေအတွက်: {}", count);
```

## Destructuring

```rust
// tuple
let (x, y, z) = (1, 2, 3);

// struct
struct Point { x: i32, y: i32 }
let Point { x: a, y: b } = Point { x: 10, y: 20 };
// or shorthand
let Point { x, y } = Point { x: 10, y: 20 };

// enum
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

let msg = Message::Move { x: 10, y: 20 };
match msg {
    Message::Quit => println!("Quit"),
    Message::Move { x, y } => println!("Move to ({}, {})", x, y),
    Message::Write(text) => println!("Text: {}", text),
}
```

## Pattern Modifiers

```rust
// _ က match မလုပ်ခြင်း
let _x = 5; // unused warning မပေးပါဘူး

// .. ကကျန်တာတွေကို ignore လုပ်ခြင်း
let (first, .., last) = (1, 2, 3, 4, 5);
// first = 1, last = 5

// @ binding
let msg = Message::Move { x: 5, y: 10 };
match msg {
    Message::Move { x: x_val @ 1..=10, y } => {
        println!("x က 1-10 အတွင်း: {}", x_val);
    }
    _ => println!("အခြား"),
}
```

## Reference Matching

```rust
let reference = &4;
match reference {
    &val => println!("Value: {}", val),
}

// or dereference first
match *reference {
    val => println!("Value: {}", val),
}
```

## လေ့ကျင့်ခန်း

1. match expression ဖြင့် number to Myanmar word ပြောင်းပါ (၁, ၂, ၃...)
2. nested struct ကို destructuring လုပ်ပါ
3. `@` binding သုံးတဲ့ example ရေးပါ
