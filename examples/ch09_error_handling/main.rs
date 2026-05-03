// ============================================================
// အခန်း ၉ - Error Handling (အမှားကိုင်တွယ်ခြင်း)
// panic!, Result<T,E>, unwrap, expect, ? operator, custom error
// ============================================================
// Rust မှာ error ၂ မျိုးရှိ:
// 1. panic! - recover မလုပ်နိုင်တဲ့ error
// 2. Result<T,E> - recover လုပ်နိုင်တဲ့ error

use std::num::ParseIntError;
use std::fmt;

// ---- Custom Error Type ----
#[derive(Debug)]
enum AppError {
    NotFound(String),
    ParseError(ParseIntError),
    InvalidInput(String),
}

// Display trait implement (error message ပြရန်)
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::NotFound(name) => write!(f, "'{}' ကိုမတွေ့ပါ", name),
            AppError::ParseError(e) => write!(f, "parse error: {}", e),
            AppError::InvalidInput(msg) => write!(f, "invalid: {}", msg),
        }
    }
}

// From trait (error conversion)
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::ParseError(e)
    }
}

fn main() {
    // ---- Result<T, E> ----
    println!("--- Result<T, E> ---");
    let good: Result<i32, String> = Ok(42);
    let bad: Result<i32, String> = Err(String::from("error!"));

    match good {
        Ok(val) => println!("good: {}", val),
        Err(e) => println!("error: {}", e),
    }

    match bad {
        Ok(val) => println!("good: {}", val),
        Err(e) => println!("error: {}", e),
    }

    // ---- unwrap ----
    println!("\n--- unwrap ---");
    let x: Result<i32, &str> = Ok(10);
    println!("unwrap: {}", x.unwrap()); // Ok ရင် value ပြန်

    // expect (unwrap + custom message)
    println!("expect: {}", x.expect("should have value"));

    // ❌ unwrap on Err → panic!
    // let y: Result<i32, &str> = Err("fail");
    // y.unwrap(); // panic!

    // ---- unwrap_or, unwrap_or_else ----
    println!("\n--- unwrap_or ---");
    let err: Result<i32, &str> = Err("not found");
    println!("unwrap_or(0): {}", err.unwrap_or(0));
    println!("unwrap_or_default: {}", err.unwrap_or_default());

    // ---- Result functions ----
    println!("\n--- Result Functions ---");
    fn parse_number(s: &str) -> Result<i32, ParseIntError> {
        s.trim().parse::<i32>()
    }

    // is_ok, is_err
    let r1 = parse_number("42");
    let r2 = parse_number("abc");
    println!("'42' → ok={}, err={}", r1.is_ok(), r1.is_err());
    println!("'abc' → ok={}, err={}", r2.is_ok(), r2.is_err());

    // map
    let doubled = parse_number("21").map(|n| n * 2);
    println!("map: {:?}", doubled);

    // map_err
    let mapped_err = parse_number("abc").map_err(|e| format!("Parse failed: {}", e));
    println!("map_err: {:?}", mapped_err);

    // ---- ? operator (error propagation) ----
    println!("\n--- ? Operator ---");
    match calculate("10", "20") {
        Ok(val) => println!("10 + 20 = {}", val),
        Err(e) => println!("error: {}", e),
    }
    match calculate("abc", "20") {
        Ok(val) => println!("abc + 20 = {}", val),
        Err(e) => println!("error: {}", e),
    }

    // ---- Custom error ----
    println!("\n--- Custom Error ---");
    match find_user_age("မောင်") {
        Ok(age) => println!("age: {}", age),
        Err(e) => println!("error: {}", e),
    }
    match find_user_age("ဇော်") {
        Ok(age) => println!("age: {}", age),
        Err(e) => println!("error: {}", e),
    }

    // ---- panic! (recover မလုပ်နိုင်) ----
    println!("\n--- panic! (commented out) ---");
    // panic!("ဒါက crash ဖြစ်မယ်!");  // ❌ program ရပ်
    println!("panic! ကို serious error အတွက်သာသုံးပါ");
    println!("Result ကို recover လုပ်နိုင်တဲ့ error အတွက်သုံးပါ");

    // ---- Option နဲ့ Result ပေါင်းသုံး ----
    println!("\n--- Option + Result ---");
    let values = vec!["42", "abc", "100", "xyz"];
    for v in &values {
        match parse_and_double(v) {
            Some(result) => println!("  {} → {}", v, result),
            None => println!("  {} → parse failed", v),
        }
    }

    // ---- collect Result ----
    println!("\n--- Collect Results ---");
    let strings = vec!["1", "2", "3", "4", "5"];
    let numbers: Result<Vec<i32>, _> = strings.iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("all parsed: {:?}", numbers);

    let mixed = vec!["1", "two", "3"];
    let result: Result<Vec<i32>, _> = mixed.iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("mixed parse: {:?}", result);
}

// ? operator ဖြင့် error propagation
fn calculate(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = a.trim().parse::<i32>()?; // error → early return
    let y = b.trim().parse::<i32>()?;
    Ok(x + y)
}

// custom error + ?
fn find_user_age(name: &str) -> Result<u32, AppError> {
    match name {
        "မောင်" => Ok(25),
        "မြ" => Ok(30),
        _ => Err(AppError::NotFound(name.to_string())),
    }
}

fn parse_and_double(s: &str) -> Option<i32> {
    s.parse::<i32>().ok().map(|n| n * 2)
}
