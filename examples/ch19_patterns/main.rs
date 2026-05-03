// အခန်း ၁၉: Pattern Matching - ပုံစံကိုက်ညီခြင်း
// Rust ရဲ့ pattern matching စွမ်းရည်များ

fn main() {
    // ===== match ဖြင့် literal matching =====
    let number = 13;
    match number {
        1 => println!("တစ်"),
        2..=9 => println!("တစ်လုံးဂဏန်း"),
        10..=99 => println!("နှစ်လုံးဂဏန်း"),
        _ => println!("ကြီးတဲ့ဂဏန်း"),
    }

    // ===== multiple patterns =====
    let x = 4;
    match x {
        1 | 2 => println!("တစ် သို့ နှစ်"),
        3..=5 => println!("သုံးမှ ငါး"),
        _ => println!("အခြား"),
    }

    // ===== destructuring structs =====
    struct Point {
        x: i32,
        y: i32,
    }

    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("y axis ပေါ်မှာ: y = {}", y),
        Point { x, y: 0 } => println!("x axis ပေါ်မှာ: x = {}", x),
        Point { x, y } => println!("({}, {})", x, y),
    }

    // ===== destructuring enums =====
    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        Color(u8, u8, u8),
    }

    let messages = vec![
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("မင်္ဂလာပါ")),
        Message::Color(255, 0, 0),
    ];

    for msg in &messages {
        match msg {
            Message::Quit => println!("Quit message"),
            Message::Move { x, y } => println!("Move to ({}, {})", x, y),
            Message::Write(text) => println!("Text: {}", text),
            Message::Color(r, g, b) => println!("Color: #{:02x}{:02x}{:02x}", r, g, b),
        }
    }

    // ===== destructuring nested =====
    enum Color {
        Rgb(u8, u8, u8),
        Hsl(u16, u8, u8),
    }

    let color = Color::Rgb(255, 128, 0);
    match color {
        Color::Rgb(r, g, b) => println!("RGB({}, {}, {})", r, g, b),
        Color::Hsl(h, s, l) => println!("HSL({}, {}, {})", h, s, l),
    }

    // ===== @ bindings =====
    let age = 25;
    match age {
        0 => println!("မွေးကင်းစ"),
        n @ 1..=12 => println!("ကလေး: {} နှစ်", n),
        n @ 13..=19 => println!("ဆယ်ကျော်သက်: {} နှစ်", n),
        n @ 20..=64 => println!("လူကြီး: {} နှစ်", n),
        n => println!("သက်ကြီး: {} နှစ်", n),
    }

    // ===== match guards =====
    let num = Some(4);
    match num {
        Some(x) if x < 0 => println!("အနုတ်: {}", x),
        Some(x) if x == 0 => println!("သုည"),
        Some(x) => println!("အပေါင်း: {}", x),
        None => println!("None"),
    }

    // ===== if let =====
    let favorite_color: Option<&str> = Some("အနီရောင်");
    if let Some(color) = favorite_color {
        println!("ကြိုက်တဲ့အရောင်: {}", color);
    }

    // ===== while let =====
    let mut stack = vec![1, 2, 3, 4, 5];
    while let Some(top) = stack.pop() {
        println!("pop: {}", top);
    }

    // ===== let-else =====
    let config_max = Some(3u8);
    let Some(max) = config_max else {
        println!("config မရှိပါ");
        return;
    };
    println!("max = {}", max);

    // ===== ignore patterns =====
    let (x, _, z) = (1, 2, 3); // _ က second value ကို ignore လုပ်ပါတယ်
    println!("x={}, z={}", x, z);

    let (.., last) = (1, 2, 3, 4, 5); // .. ကကျန်တာတွေ ignore
    println!("last = {}", last);

    // ===== reference matching =====
    let reference = &4;
    match reference {
        &val => println!("matched: {}", val),
    }

    // or dereference
    match *reference {
        val => println!("dereferenced: {}", val),
    }
}
