# Test အဖွဲ့အစည်း (Test Organization)

## Unit Tests vs Integration Tests

- **Unit tests**: code နဲ့ အတူတူရှိတယ်, internal logic စစ်တယ်
- **Integration tests**: external API စစ်တယ်, `tests/` directory ထဲမှာရှိတယ်

## Unit Test ဖွဲ့စည်းပုံ

```rust
// src/lib.rs
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn internal_add(a: i32, b: i32) -> i32 {
    a + b + 1 // internal helper
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(1, 2), 3);
    }

    // private function ကိုလည်း test လုပ်နိုင်ပါတယ်
    #[test]
    fn test_internal() {
        assert_eq!(internal_add(1, 2), 4);
    }
}
```

## Integration Test ဖွဲ့စည်းပုံ

```rust
// tests/common/mod.rs - shared helper code
pub fn setup() {
    // test setup logic
}

// tests/api_test.rs
use my_crate::add;

#[test]
fn test_public_api() {
    assert_eq!(add(10, 20), 30);
}
```

## Tips

1. Unit tests: `#[cfg(test)] mod tests {}` ထဲမှာ ရေးပါ
2. Integration tests: `tests/` directory ထဲမှာ ရေးပါ
3. Shared code: `tests/common/mod.rs` ထဲမှာ ထားပါ
4. Documentation tests: doc comment ထဲမှာ test ရေးနိုင်ပါတယ်

## လေ့ကျင့်ခန်း

1. Unit tests နှင့် integration tests နှစ်မျိုးလုံးပါတဲ့ library project တစ်ခုဖန်တီးပါ
2. doc test ရေးပါ
