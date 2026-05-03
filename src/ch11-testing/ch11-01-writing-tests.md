# Test ရေးခြင်း (Writing Tests)

Rust မှာ test ဆိုတာ `#[test]` attribute ပါတဲ့ function တစ်ခုပါ။

## ပထမဆုံး Test

```rust
// ဒီ function က addition မှန်ကန်ကြောင်း စစ်ဆေးပါတယ်
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)] // test module ကို test build မှာပဲ compile လုပ်ပါ
mod tests {
    use super::*; // အပေါ်က function တွေကို ယူသုံးပါ

    #[test] // ဒါ test function ဖြစ်ကြောင်း သတ်မှတ်ပါတယ်
    fn test_add_positive() {
        let result = add(2, 3);
        assert_eq!(result, 5); // ရလဒ် 5 ဖြစ်ရမယ်
    }

    #[test]
    fn test_add_negative() {
        let result = add(-1, -1);
        assert_eq!(result, -2);
    }

    #[test]
    fn test_add_zero() {
        assert_eq!(add(0, 0), 0);
    }
}
```

## Assert Macros များ

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_assert_macro() {
        // assert! - boolean စစ်ဆေးခြင်း
        let x = 5;
        assert!(x > 0, "x က 0 ထက်ကြီးရမယ်, x = {}", x);
    }

    #[test]
    fn test_assert_eq() {
        // assert_eq! - တန်းတူစစ်ဆေးခြင်း
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn test_assert_ne() {
        // assert_ne! - မတူညီစစ်ဆေးခြင်း
        assert_ne!(2 + 2, 5);
    }

    #[test]
    #[should_panic] // panic ထွက်မှ test pass ဖြစ်ပါတယ်
    fn test_panic() {
        let v = vec![1, 2, 3];
        v[99]; // index out of bounds → panic
    }

    #[test]
    // Result<T, E> ဖြင့် test ရေးခြင်း
    fn test_with_result() -> Result<(), String> {
        let result = add(2, 2);
        if result == 4 {
            Ok(())
        } else {
            Err(String::from("2 + 2 က 4 ဖြစ်ရမယ်"))
        }
    }
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## Custom Failure Message

```rust
fn greeting(name: &str) -> String {
    format!("မင်္ဂလာပါ {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_contains_name() {
        let result = greeting("Rust");
        assert!(
            result.contains("Rust"),
            "Greeting မှာ နာမည်ပါရမယ်, ရလဒ်: {}",
            result
        );
    }
}
```

## လေ့ကျင့်ခန်း

1. `multiply(a, b)` function ရေးပြီး test ၃ ခုရေးပါ
2. `is_even(n)` function ရေးပြီး `assert!` ဖြင့် test ရေးပါ
3. `divide(a, b)` function ရေးပြီး divide by zero case ကို `#[should_panic]` ဖြင့် test ရေးပါ
