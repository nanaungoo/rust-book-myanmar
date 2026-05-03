// ============================================================
// အခန်း ၆ - Enums (အမျိုးအစားခွဲခြင်း)
// enum with data, Option<T>, different variant types
// ============================================================

// ---- enum ရိုးရှင်း ----
#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

// ---- enum with data (variant တစ်ခုချင်းစီမှာ data ကွဲ) ----
#[derive(Debug)]
enum Shape {
    Circle(f64),                    // radius
    Rectangle(f64, f64),            // width, height
    Triangle(f64, f64, f64),        // ဘေး ၃ ခု
}

// ---- enum with struct-like variants ----
#[derive(Debug)]
enum Message {
    Quit,                           // data မပါ
    Echo(String),                   // String data
    Move { x: i32, y: i32 },        // named fields
    Color(u8, u8, u8),              // tuple data
}

// ---- enum with methods ----
impl Message {
    fn process(&self) {
        match self {
            Message::Quit => println!("  ထွက်ပါတယ်"),
            Message::Echo(text) => println!("  echo: {}", text),
            Message::Move { x, y } => println!("  move to ({}, {})", x, y),
            Message::Color(r, g, b) => println!("  color: #{:02x}{:02x}{:02x}", r, g, b),
        }
    }
}

// ---- Option<T> - value ရှိ/မရှိ ကိုင်တွယ်ခြင်း ----
// Option<T> သည် enum ဖြစ်ပြီး:
// Some(T) - value ရှိ
// None - value မရှိ
// null/nil ကို Rust မှာ Option ဖြင့်ကိုင်တွယ်

fn find_user(id: u32) -> Option<String> {
    match id {
        1 => Some(String::from("မောင်")),
        2 => Some(String::from("မြ")),
        _ => None, // မတွေ့
    }
}

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    // ---- enum အသုံးပြုခြင်း ----
    println!("--- Basic Enum ---");
    let dir = Direction::North;
    println!("direction: {:?}", dir);

    // ---- enum with data ----
    println!("\n--- Shape Enum ---");
    let shapes = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(10.0, 20.0),
        Shape::Triangle(3.0, 4.0, 5.0),
    ];

    for shape in &shapes {
        let area = match shape {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        };
        println!("{:?} → ဧရိယာ = {:.2}", shape, area);
    }

    // ---- Message enum ----
    println!("\n--- Message Enum ---");
    let messages = vec![
        Message::Quit,
        Message::Echo(String::from("မင်္ဂလာပါ")),
        Message::Move { x: 10, y: 20 },
        Message::Color(255, 128, 0),
    ];

    for msg in &messages {
        msg.process();
    }

    // ---- Option<T> ----
    println!("\n--- Option<T> ---");
    // Some နဲ့ None
    let some_number: Option<i32> = Some(42);
    let no_number: Option<i32> = None;
    println!("some: {:?}, none: {:?}", some_number, no_number);

    // Option unwrap
    println!("some value = {}", some_number.unwrap());
    // println!("{}", no_number.unwrap()); // ❌ panic!

    // safe unwrap
    println!("safe unwrap = {}", no_number.unwrap_or(0));

    // Option ဖြင့် function ခေါ်
    println!("\n--- Option Functions ---");
    let user1 = find_user(1);
    let user99 = find_user(99);

    match user1 {
        Some(name) => println!("user 1: {}", name),
        None => println!("user 1: မတွေ့ပါ"),
    }

    match user99 {
        Some(name) => println!("user 99: {}", name),
        None => println!("user 99: မတွေ့ပါ"),
    }

    // if let ဖြင့် Option ကိုင်တွယ်
    if let Some(name) = find_user(2) {
        println!("user 2: {}", name);
    }

    // Option method များ
    println!("\n--- Option Methods ---");
    let result = divide(10.0, 3.0);
    println!("10/3 = {:?}", result);

    let result2 = divide(10.0, 0.0);
    println!("10/0 = {:?}", result2);

    // map ဖြင့် Option transform
    let doubled = some_number.map(|n| n * 2);
    println!("42 * 2 = {:?}", doubled);

    // and_then (flatmap)
    let nested = Some(Some(5));
    let flat = nested.and_then(|inner| inner);
    println!("flattened: {:?}", flat);
}
