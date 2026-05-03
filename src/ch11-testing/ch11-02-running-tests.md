# Test ပြေးခြင်း (Running Tests)

## Test ပြေးနည်း

```bash
# test အားလုံးပြေးခြင်း
cargo test

# specific test ပြေးခြင်း
cargo test test_add_positive

# test output ပြခြင်း
cargo test -- --show-output

# test တစ်ခုတည်းပြေးခြင်း
cargo test --exact test_add_positive

# thread count သတ်မှတ်ခြင်း
cargo test -- --test-threads=1
```

## Test Output

```
running 3 tests
test tests::test_add_positive ... ok
test tests::test_add_negative ... ok
test tests::test_add_zero ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## Ignoring Tests

```rust
#[cfg(test)]
mod tests {
    #[test]
    #[ignore] // ဒီ test ကို default skip လုပ်ပါတယ်
    fn expensive_test() {
        // ကြာကြာပြေးရတဲ့ test
        assert_eq!(1 + 1, 2);
    }
}
```

```bash
# ignored tests ပါပြေးခြင်း
cargo test -- --ignored
```

## Integration Tests

```
project/
├── src/
│   └── lib.rs
└── tests/          ← integration tests
    └── integration_test.rs
```

```rust
// tests/integration_test.rs
use my_crate::add;

#[test]
fn it_adds_numbers() {
    assert_eq!(add(2, 3), 5);
}
```

## လေ့ကျင့်ခန်း

1. `cargo test -- --show-output` ဖြင့် test ပြေးကြည့်ပါ
2. `#[ignore]` attribute ပါတဲ့ test ရေးပြီး `--ignored` ဖြင့် ပြေးကြည့်ပါ
3. integration test file တစ်ခုရေးပါ
