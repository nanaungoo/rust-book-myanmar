// ============================================================
// အခန်း ၆ - Match (ကိုက်ညီမှု)
// match expression, patterns, if let
// ============================================================

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: &Coin) -> u32 {
    // match expression - တန်ဖိုးပြန်နိုင်
    match coin {
        Coin::Penny => {
            println!("  Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

// ---- Option<T> ကို match ဖြင့်ကိုင်တွယ် ----
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    // ---- basic match ----
    println!("--- Basic Match ---");
    let coins = vec![Coin::Penny, Coin::Dime, Coin::Quarter, Coin::Nickel];
    for coin in &coins {
        println!("{:?} = {} cents", coin, value_in_cents(coin));
    }

    // ---- Option match ----
    println!("\n--- Option Match ---");
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("5+1 = {:?}, None+1 = {:?}", six, none);

    // ---- match ကို expression အဖြစ်သုံး ----
    println!("\n--- Match as Expression ---");
    let number = 13;
    let description = match number {
        1 => "တစ်",
        2 => "နှစ်",
        3..=9 => "တစ်လက်မခုနစ်", // range pattern
        10 | 11 | 12 => "ဆယ်ဂဏန်း",
        _ => "အခြား", // default (wildcard)
    };
    println!("{} = {}", number, description);

    // ---- တန်ဖိုးဖမ််းယူခြင်း (binding) ----
    println!("\n--- Match Bindings ---");
    let x = 5;
    match x {
        1 => println!("တစ်"),
        n @ 2..=5 => println!("2-5 range ထဲက: {}", n), // @ binding
        _ => println!("အခြား"),
    }

    // ---- match ဖြင့် enum destructuring ----
    println!("\n--- Enum Destructuring ---");
    #[derive(Debug)]
    enum Event {
        Click { x: i32, y: i32 },
        KeyPress(char),
        Resize(u32, u32),
        Close,
    }

    let events = vec![
        Event::Click { x: 100, y: 200 },
        Event::KeyPress('A'),
        Event::Resize(1920, 1080),
        Event::Close,
    ];

    for event in &events {
        match event {
            Event::Click { x, y } => println!("click at ({}, {})", x, y),
            Event::KeyPress(key) => println!("key: '{}'", key),
            Event::Resize(w, h) => println!("resize to {}×{}", w, h),
            Event::Close => println!("close"),
        }
    }

    // ---- if let - match ရဲ့ shorthand ----
    println!("\n--- if let ---");
    let config_max: Option<u8> = Some(3);

    // match ဖြင့်
    match config_max {
        Some(max) => println!("max (match): {}", max),
        _ => (), // None case ကို ignore
    }

    // if let ဖြင့် (ပိုတိုတောင်း)
    if let Some(max) = config_max {
        println!("max (if let): {}", max);
    }

    // if let + else
    let value: Option<i32> = None;
    if let Some(v) = value {
        println!("value: {}", v);
    } else {
        println!("value is None");
    }

    // ---- while let ----
    println!("\n--- while let ---");
    let mut stack = vec![1, 2, 3, 4, 5];
    // pop() သည် Option<T> ပြန်
    while let Some(top) = stack.pop() {
        print!("{} ", top);
    }
    println!();

    // ---- match guards ----
    println!("\n--- Match Guards ---");
    let num = Some(4);
    match num {
        Some(x) if x < 0 => println!("အနုတ်: {}", x),
        Some(x) if x == 0 => println!("သုည"),
        Some(x) => println!("အပေါင်း: {}", x),
        None => println!("မရှိ"),
    }

    // ---- exhaustive matching ----
    println!("\n--- Exhaustive Match ---");
    let boolean = true;
    let result = match boolean {
        true => "ဟုတ်တယ်",
        false => "မဟုတ်ဘူး",
        // _ => မလို - exhaustive ဖြစ်ပြီးသား
    };
    println!("boolean = {}", result);
}
