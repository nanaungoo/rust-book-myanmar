# Control Flow

Control flow သည် program ရဲ့ execution order ကို ထိန်းချုပ်ပေးပါတယ်။ Rust မှာ `if`, `loop`, `while`, `for` တို့ကို အသုံးပြုပါတယ်။

## if Expressions

```rust
fn main() {
    let number = 3;
    
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}
```

### if-else if-else

```rust
fn main() {
    let number = 6;
    
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}
```

### if ကို let Statement မှာ သုံးခြင်း

Rust မှာ `if` သည် expression ဖြစ်တဲ့အတွက် `let` မှာ သုံးလို့ရပါတယ် -

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };
    
    println!("The value of number is: {}", number);
}
```

**မှတ်ချက်** - if-else branches များရဲ့ return type တူညီရပါမယ်။

## Loops

### loop

`loop` သည် အဆုံးမဲ့ loop ဖြစ်ပါတယ် -

```rust
fn main() {
    let mut counter = 0;
    
    loop {
        counter += 1;
        println!("Counter: {}", counter);
        
        if counter >= 5 {
            break;
        }
    }
}
```

### loop with Return Value

`loop` မှ value ပြန်ခြင်း -

```rust
fn main() {
    let mut counter = 0;
    
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    
    println!("The result is: {}", result); // 20
}
```

### Loop Labels

Nested loops မှာ label သုံးပြီး break/continue လုပ်ခြင်း -

```rust
fn main() {
    let mut count = 0;
    
    'outer: loop {
        println!("Outer loop");
        let mut remaining = 10;
        
        loop {
            println!("Inner loop: {}", remaining);
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'outer;
            }
            remaining -= 1;
        }
        
        count += 1;
    }
    
    println!("End! count = {}", count);
}
```

### while Loop

Condition ရှိသော loop -

```rust
fn main() {
    let mut number = 3;
    
    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }
    
    println!("LIFTOFF!!!");
}
```

### for Loop

Collection များကို iterate လုပ်ခြင်း -

```rust
fn main() {
    let a = [10, 20, 30, 40, 50];
    
    for element in a {
        println!("the value is: {}", element);
    }
}
```

### for Loop with Range

```rust
fn main() {
    // 1 မှ 4 အထိ
    for number in 1..5 {
        println!("{}!", number);
    }
    
    // 1 မှ 5 အထိ (inclusive)
    for number in 1..=5 {
        println!("{}!", number);
    }
    
    // Reverse
    for number in (1..=5).rev() {
        println!("{}!", number);
    }
}
```

## Loop နှင့် while ကွာခြားချက်

```rust
fn main() {
    // while loop
    let mut i = 0;
    while i < 5 {
        println!("while: {}", i);
        i += 1;
    }
    
    // for loop (ပိုကောင်းပါတယ်)
    for i in 0..5 {
        println!("for: {}", i);
    }
}
```

`for` loop သည် index error များကို ရှောင်ရှားနိုင်ပြီး ပိုပြီး idiomatic ဖြစ်ပါတယ်။

---

## လေ့ကျင့်ခန်း

1. Temperature ကို စစ်ဆေးပြီး message ပြတဲ့ if-else ရေးပါ
2. `loop` ဖြင့် ၁ မှ ၁၀ အထိ ပေါင်းပါ
3. `for` loop ဖြင့် multiplication table ရေးပါ
4. FizzBuzz ဂိမ်းကို ရေးပါ (၃ နဲ့စားရင် Fizz, ၅ နဲ့စားရင် Buzz, ၂ ခုလုံးဆို FizzBuzz)
