// ============================================================
// အခန်း ၁၁ - Testing (စမ်းသပ်ခြင်း)
// #[test], assert!, assert_eq!, #[should_panic], Result in tests
// ============================================================
// Rust မှာ testing built-in ပါဝင်
// cargo test ဖြင့် run လုပ်နိုင်

// ---- စမ်းသပ်မယ့် function များ ----
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("zero division"))
    } else {
        Ok(a / b)
    }
}

struct Calculator {
    value: f64,
}

impl Calculator {
    fn new() -> Calculator {
        Calculator { value: 0.0 }
    }

    fn add(&mut self, n: f64) -> &mut Self {
        self.value += n;
        self
    }

    fn subtract(&mut self, n: f64) -> &mut Self {
        self.value -= n;
        self
    }

    fn result(&self) -> f64 {
        self.value
    }
}

// ---- Test module ----
// #[cfg(test)] = test configuration, compile time မှာ test-only
#[cfg(test)]
mod tests {
    // parent module ၏ items ကို import
    use super::*;

    // ---- basic test ----
    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);        // equal check
        assert_eq!(add(-1, 1), 0);       // negative number
        assert_eq!(add(0, 0), 0);        // zero
    }

    // ---- assert! macro ----
    #[test]
    fn test_assert_macro() {
        let result = add(10, 20);
        assert!(result == 30);             // boolean assertion
        assert!(result > 0, "result should be positive"); // with message
    }

    // ---- assert_eq! and assert_ne! ----
    #[test]
    fn test_assert_eq_ne() {
        assert_eq!(multiply(3, 4), 12);   // ==
        assert_ne!(multiply(3, 4), 10);   // !=
        assert_eq!(multiply(0, 100), 0);  // zero case
    }

    // ---- should_panic ----
    // panic ဖြစ်သင့်တဲ့ case ကိုစစ်
    #[test]
    #[should_panic(expected = "zero division")]
    fn test_divide_by_zero() {
        divide(10.0, 0.0).unwrap(); // panic ဖြစ်သင့်
    }

    // ---- Result in tests ----
    // Result<i32, String> return ဖြင့် ? operator သုံးနိုင်
    #[test]
    fn test_divide_ok() -> Result<(), String> {
        let result = divide(10.0, 2.0)?;
        assert_eq!(result, 5.0);
        Ok(())
    }

    #[test]
    fn test_divide_result() -> Result<(), String> {
        let result = divide(7.0, 2.0)?;
        assert!((result - 3.5).abs() < f64::EPSILON);
        Ok(())
    }

    // ---- calculator tests ----
    #[test]
    fn test_calculator() {
        let mut calc = Calculator::new();
        calc.add(10.0).add(5.0).subtract(3.0);
        assert_eq!(calc.result(), 12.0);
    }

    // ---- custom failure message ----
    #[test]
    fn test_with_message() {
        let name = "Rust";
        assert!(
            name.len() > 0,
            "name should not be empty, got: '{}'",
            name
        );
    }
}

// ---- main (ဒီ program ကို run လုပ်နိုင်) ----
fn main() {
    println!("=== Rust Testing Demo ===");
    println!();
    println!("ဒီ file ကို test လုပ်ရန်:");
    println!("  rustc --test main.rs && ./main");
    println!("  (or) cargo test (if in cargo project)");
    println!();

    // ---- assert! in main ----
    println!("--- Assertions in Main ---");
    let result = add(2, 3);
    assert_eq!(result, 5, "2 + 3 should be 5");
    println!("✅ add(2, 3) = {}", result);

    let product = multiply(6, 7);
    assert_eq!(product, 42);
    println!("✅ multiply(6, 7) = {}", product);

    match divide(10.0, 3.0) {
        Ok(val) => println!("✅ divide(10, 3) = {:.4}", val),
        Err(e) => println!("❌ error: {}", e),
    }

    match divide(5.0, 0.0) {
        Ok(_) => println!("❌ should have failed"),
        Err(e) => println!("✅ expected error: {}", e),
    }

    // ---- debug_assert! (debug mode မှာသာစစ်) ----
    println!("\n--- debug_assert! ---");
    debug_assert!(true, "only checked in debug mode");
    println!("debug_assert! = debug build မှာသာစစ်");

    // ---- Test summary ----
    println!("\n--- Test Types Summary ---");
    println!("assert!(condition)         → boolean စစ်");
    println!("assert_eq!(a, b)           → a == b စစ်");
    println!("assert_ne!(a, b)           → a != b စစ်");
    println!("#[should_panic]            → panic ဖြစ်သင့်");
    println!("Result<(), String>         → ? operator သုံး");
    println!("#[ignore]                  → test ကျော်");
    println!("cargo test -- --show-output → output ပြ");
}
