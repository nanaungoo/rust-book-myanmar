# Functions

Functions များသည် Rust program တိုင်းမှာ မရှိမဖြစ် လိုအပ်ပါတယ်။ `fn` keyword ဖြင့် function များကို ကြေညာပါတယ်။

## Function ကြေညာခြင်း

```rust
fn main() {
    println!("Hello from main!");
    another_function();
}

fn another_function() {
    println!("Hello from another function!");
}
```

Function များကို `main` function ရှေ့နောက် မည်သည့်နေရာတွင်မဆို ထားလို့ရပါတယ်။

## Parameters များ

Function များကို parameters များဖြင့် သတ်မှတ်လို့ရပါတယ် -

```rust
fn main() {
    greet("Aung");
    greet("Mya");
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}
```

Parameter type ကို အမြဲတမ်း သတ်မှတ်ပေးရပါမယ် -

```rust
fn add(x: i32, y: i32) {
    println!("Sum: {}", x + y);
}

fn main() {
    add(5, 10);
}
```

## Statements နှင့် Expressions

Rust မှာ statement နှင့် expression ကွာခြားပါတယ် -

### Statements

Statement များသည် action ကို လုပ်ဆောင်ပြီး value မပြန်ပါ -

```rust
fn main() {
    let x = 5; // statement
}
```

### Expressions

Expression များသည် value ကို ပြန်ပေးပါတယ် -

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1 // semicolon မပါ - expression
    };
    println!("The value of y is: {}", y); // 4
}
```

Semicolon ထည့်လိုက်ရင် statement ဖြစ်သွားပြီး value မပြန်တော့ပါ -

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1; // semicolon ပါ - statement, value မပြန်ပါ
    };
    // y သည် () (unit type) ဖြစ်ပါတယ်
}
```

## Return Values

Function မှ value ပြန်ခြင်း -

```rust
fn five() -> i32 {
    5 // expression - semicolon မပါ
}

fn main() {
    let x = five();
    println!("The value of x is: {}", x);
}
```

Parameter ရှိသော return function -

```rust
fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn main() {
    let result = add(5, 10);
    println!("Sum: {}", result); // 15
}
```

## Return Statement

`return` keyword ကိုလည်း သုံးလို့ရပါတယ် -

```rust
fn add(x: i32, y: i32) -> i32 {
    return x + y;
}
```

ဒါပေမယ့် Rust မှာ expression ကို function body ရဲ့ နောက်ဆုံးမှာ ထားတာ ပိုပြီး idiomatic ဖြစ်ပါတယ်။

## Multiple Parameters

```rust
fn print_info(name: &str, age: u32, city: &str) {
    println!("Name: {}, Age: {}, City: {}", name, age, city);
}

fn main() {
    print_info("Aung", 25, "Yangon");
}
```

## Function with Early Return

```rust
fn abs_value(x: i32) -> i32 {
    if x < 0 {
        return -x; // early return
    }
    x
}

fn main() {
    println!("abs(-5) = {}", abs_value(-5));  // 5
    println!("abs(3) = {}", abs_value(3));    // 3
}
```

---

## လေ့ကျင့်ခန်း

1. Parameter ၂ ခုယူပြီး မြှောက်ပေးတဲ့ function ရေးပါ
2. Celsius ကို Fahrenheit ပြောင်းပေးတဲ့ function ရေးပါ
3. Expression နှင့် statement ကွာခြားချက်ကို စမ်းကြည့်ပါ
4. Return value ရှိသော function ရေးပါ

ဆက်လက်ဖတ်ရှုပါ → [Comments](ch03-04-comments.md)
