# Appendix C: Derivable Traits

`#[derive]` attribute ဖြင့် auto-generate လုပ်နိုင်တဲ့ traits များ စာရင်းပါ။

## Debug

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{:?}", p);  // Point { x: 1, y: 2 }
    println!("{:#?}", p); // pretty print
}
```

## Clone နှင့် Copy

```rust
#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1; // copy, not move
    println!("{:?} {:?}", p1, p2);
}
```

## PartialEq နှင့် Eq

```rust
#[derive(PartialEq, Eq)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

fn main() {
    let red = Color { r: 255, g: 0, b: 0 };
    let blue = Color { r: 0, g: 0, b: 255 };
    println!("တူသလား: {}", red == blue); // false
}
```

## Hash

```rust
use std::collections::HashMap;

#[derive(Hash, Eq, PartialEq)]
struct StudentId {
    year: u16,
    number: u16,
}

fn main() {
    let mut grades: HashMap<StudentId, char> = HashMap::new();
    let id = StudentId { year: 2024, number: 1 };
    grades.insert(id, 'A');
}
```

## Default

```rust
#[derive(Default)]
struct Config {
    width: u32,    // default: 0
    height: u32,   // default: 0
    title: String, // default: ""
}

fn main() {
    let config = Config::default();
    // or partial default
    let config = Config {
        width: 800,
        ..Default::default()
    };
}
```

## Ord နှင့် PartialOrd

```rust
#[derive(PartialOrd, Ord, PartialEq, Eq)]
struct Score {
    points: u32,
}

fn main() {
    let mut scores = vec![
        Score { points: 85 },
        Score { points: 92 },
        Score { points: 78 },
    ];
    scores.sort(); // Ord trait ကြောင့် sort လုပ်နိုင်ပါတယ်
}
```

## Summary Table

| Trait | အသုံးပြုပုံ |
|-------|------------|
| `Debug` | Debug output (`{:?}`) |
| `Clone` | Deep copy (`.clone()`) |
| `Copy` | Implicit copy (stack-only types) |
| `PartialEq` | `==` operator |
| `Eq` | Total equality |
| `PartialOrd` | `<`, `>`, `<=`, `>=` |
| `Ord` | Total ordering |
| `Hash` | HashMap key အဖြစ်သုံးခြင်း |
| `Default` | Default value ဖန်တီးခြင်း |
