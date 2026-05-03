# အခန်း ၂: Guessing Game ဂိမ်း

ဒီအခန်းမှာ ရိုးရှင်းတဲ့ guessing game ဂိမ်းတစ်ခုကို ရေးပြီး Rust ၏ အခြေခံ concept များကို လက်တွေ့လေ့လာပါမယ်။

## ဂိမ်းအကြောင်းအရာ

ဒီဂိမ်းမှာ computer က ၁ မှ ၁၀၀ အတွင်း ကိန်းဂဏန်းတစ်ခုကို ရွေးပြီး user က ခန့်မှန်းရပါမယ်။ မှန်တဲ့အထိ ထပ်ကြိုးစားရပါမယ်။

## Project ဖန်တီးခြင်း

```bash
cargo new guessing_game
cd guessing_game
```

## Dependencies ထည့်သွင်းခြင်း

`Cargo.toml` ထဲမှာ `rand` crate ကို ထည့်ပါ -

```toml
[dependencies]
rand = "0.8.5"
```

## ကုဒ်ရေးခြင်း

`src/main.rs` -

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    // ၁ မှ ၁၀၀ အတွင်း ကိန်းဂဏန်းတစ်ခုကို ကျပန်းရွေးပါ
    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess.");

        // User input ကို ဖတ်ရန် String variable ဖန်တီးပါ
        let mut guess = String::new();

        // stdin မှ input ဖတ်ပါ
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // String ကို number အဖြစ် ပြောင်းပါ
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a number!");
                continue;
            }
        };

        println!("You guessed: {}", guess);

        // နှိုင်းယှဉ်ပါ
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

## ကုဒ်ရှင်းလင်းချက်

### use Statements

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;
```

- `std::io` - input/output library
- `std::cmp::Ordering` - comparison result type
- `rand::Rng` - random number generation trait

### Variables

```rust
let mut guess = String::new();
```

- `let` - variable ကြေညာခြင်း
- `mut` - mutable (ပြောင်းလဲနိုင်သော)
- `String::new()` - empty string ဖန်တီးခြင်း

### Input ဖတ်ခြင်း

```rust
io::stdin()
    .read_line(&mut guess)
    .expect("Failed to read line");
```

- `io::stdin()` - standard input
- `read_line()` - user input ကို ဖတ်ခြင်း
- `&mut guess` - mutable reference
- `.expect()` - error handling

### Type Casting

```rust
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => {
        println!("Please type a number!");
        continue;
    }
};
```

- `trim()` - whitespace များကို ဖျက်ခြင်း
- `parse()` - string ကို number အဖြစ် ပြောင်းခြင်း
- `match` - pattern matching

### Comparison

```rust
match guess.cmp(&secret_number) {
    Ordering::Less => println!("Too small!"),
    Ordering::Greater => println!("Too big!"),
    Ordering::Equal => {
        println!("You win!");
        break;
    }
}
```

- `cmp()` - compare method
- `match` - pattern matching ဖြင့် result ကို စစ်ဆေးခြင်း

## Run လုပ်ခြင်း

```bash
cargo run
```

---

## လေ့ကျင့်ခန်း

1. ဂိမ်းကို run ပြီး ကစားကြည့်ပါ
2. ကိန်းဂဏန်းအတိုင်းအတာကို ၁ မှ ၁၀ အထိ ပြောင်းကြည့်ပါ
3. ကြိုးစားချက်အရေအတွက်ကို ရေတွက်ပြပါ
4. ကြိုးစားချက် ၅ ကြိမ်ထက်ကျော်ပါက "Game Over!" ပြပါ
