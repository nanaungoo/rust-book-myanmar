# အခန်း ၁၃.၁ - အပိတ် (Closures)

## အပိတ် (Closures) ဆိုတာ ဘာလဲ?

အပိတ် (Closure) ဆိုတာ ပတ်ဝန်းကျင် (environment) ထဲက variable တွေကို ဖမ်းယူ (capture) လုပ်နိုင်တဲ့ **anonymous function** တစ်ခု ဖြစ်ပါတယ်။ ပုံမှန် function တွေနဲ့ မတူတဲ့အချက်က ပတ်ဝန်းကျင်က variable တွေကို ကိုယ်ပိုင် scope ထဲ ဆွဲထည့်ပြီး သုံးနိုင်တာပါ။

## အပိတ် ရေးသားပုံ

အပိတ် (closure) ရေးတဲ့အခါ parameter တွေကို `| |` (pipe) နှစ်ခုကြားမှာ ထည့်ပြီး function body ကို `{ }` ထဲမှာ ရေးပါတယ်။

```rust
// အပိတ် ရေးသားပုံ အမျိုးမျိုး

// နည်းလမ်း ၁ - Type annotation မပါဘဲ
let add_one = |x| x + 1;
println!("{}", add_one(5)); // 6

// နည်းလမ်း ၂ - Type annotation ပါဝင်ခြင်း
let add_two = |x: i32| -> i32 { x + 2 };
println!("{}", add_two(5)); // 7

// နည်းလမ်း ၃ - စာကြောင်းတစ်ကြောင်းတည်း
let multiply = |a, b| a * b;
println!("{}", multiply(3, 4)); // 12
```

## ပတ်ဝန်းကျင် Variable ဖမ်းယူခြင်း (Capturing Environment Variables)

အပိတ် (closure) ရဲ့ အဓိက အားသာချက်က ပတ်ဝန်းကျင်က variable တွေကို ဖမ်းယူပြီး သုံးနိုင်တာပါ။

```rust
// ပတ်ဝန်းကျင် variable ဖမ်းယူခြင်း
let greeting = String::from("မင်္ဂလာပါ");

// greeting variable ကို ဖမ်းယူထားတဲ့ အပိတ်
let say_hello = |name| {
    println!("{}, {}!", greeting, name);
};

say_hello("ကိုမြင့်"); // "မင်္ဂလာပါ, ကိုမြင့်!"
say_hello("မမြင့်");   // "မင်္ဂလာပါ, မမြင့်!"
```

## ဖမ်းယူပုံ သုံးမျိုး (Three Capture Methods)

Rust အပိတ် (closure) တွေက variable တွေကို ဖမ်းယူပုံ သုံးမျိုး ရှိပါတယ်:

### 1. Immutable Reference ဖြင့် ဖမ်းယူခြင်း (Borrowing)

```rust
// Immutable reference ဖြင့် ဖမ်းယူခြင်း
let name = String::from("Rust");

// name ကို &name အဖြစ် ဖမ်းယူ
let print_name = || {
    println!("Name: {}", name); // read-only access
};

print_name();
print_name(); // ထပ်သုံးနိုင်
println!("ပြင်ပမှာလည်း: {}", name); // name ကို ဆက်သုံးနိုင်
```

### 2. Mutable Reference ဖြင့် ဖမ်းယူခြင်း (Mutable Borrowing)

```rust
// Mutable reference ဖြင့် ဖမ်းယူခြင်း
let mut count = 0;

// count ကို &mut count အဖြစ် ဖမ်းယူ
let mut increment = || {
    count += 1; // mutable access
    println!("ရေတွက်: {}", count);
};

increment(); // ရေတွက်: 1
increment(); // ရေတွက်: 2
increment(); // ရေတွက်: 3

// အပိတ်ပြီးသွားမှ ပြန်သုံးနိုင်
println!("နောက်ဆုံး ရေတွက်: {}", count); // 3
```

### 3. Ownership ဖြင့် ဖမ်းယူခြင်း (Move)

```rust
// Ownership ဖြင့် ဖမ်းယူခြင်း (move)
let name = String::from("Rust Myanmar");

// name ownership ကို အပိတ်ထဲ ရွှေ့
let greet = move || {
    println!("မင်္ဂလာပါ, {}!", name);
};

greet();
// println!("{}", name); // Error! name ကို ရွှေ့ပြီးပြီ
```

## အပိတ် အမျိုးအစား သုံးမျိုး (Three Closure Traits)

Rust မှာ အပိတ် (closure) တွေကို ဖမ်းယူပုံပေါ် မူတည်ပြီး trait သုံးမျိုး ခွဲထားပါတယ်:

### Fn - Immutable Reference ဖြင့် ဖမ်းယူခြင်း

```rust
// Fn trait - immutable reference ဖြင့် ဖမ်းယူ
fn call_fn<F: Fn()>(f: F) {
    f();
    f(); // ထပ်ခေါ်နိုင်
}

let message = String::from("Hello");
let print_msg = || println!("{}", message);
call_fn(print_msg);
```

### FnMut - Mutable Reference ဖြင့် ဖမ်းယူခြင်း

```rust
// FnMut trait - mutable reference ဖြင့် ဖမ်းယူ
fn call_fn_mut<F: FnMut()>(mut f: F) {
    f();
    f(); // mutable ဖြစ်တဲ့အတွက် ထပ်ခေါ်နိုင်
}

let mut count = 0;
let mut increment = || {
    count += 1;
    println!("ရေတွက်: {}", count);
};
call_fn_mut(increment);
```

### FnOnce - Ownership ဖြင့် ဖမ်းယူခြင်း

```rust
// FnOnce trait - ownership ဖြင့် ဖမ်းယူ (တစ်ခါတည်းသုံး)
fn call_fn_once<F: FnOnce()>(f: F) {
    f();
    // f(); // Error! ထပ်ခေါ်မရ
}

let name = String::from("Rust");
let consume = move || {
    println!("{}", name); // ownership ယူထား
};
call_fn_once(consume);
```

## အပိတ်ကို Parameter အဖြစ် သုံးခြင်း

Function တစ်ခုရဲ့ parameter အဖြစ် အပိတ် (closure) ကို လက်ခံနိုင်ပါတယ်။

```rust
// အပိတ်ကို parameter အဖြစ် သုံးခြင်း
fn apply_to_5<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(5)
}

let double = |x| x * 2;
let square = |x| x * x;
let add_ten = |x| x + 10;

println!("5 * 2 = {}", apply_to_5(double));   // 10
println!("5² = {}", apply_to_5(square));       // 25
println!("5 + 10 = {}", apply_to_5(add_ten)); // 15
```

## အပိတ်ကို Return Value အဖြစ် ပြန်ပေးခြင်း

```rust
// အပိတ်ကို return value အဖြစ် ပြန်ပေးခြင်း
fn make_adder(x: i32) -> impl Fn(i32) -> i32 {
    move |y| x + y
}

let add_5 = make_adder(5);
let add_10 = make_adder(10);

println!("5 + 3 = {}", add_5(3));   // 8
println!("10 + 3 = {}", add_10(3)); // 13
```

## လက်တွေ့ ဥပမာ - စီစစ်ခြင်း နှင့် ပြောင်းလဲခြင်း

```rust
// ကျောင်းသား အမှတ်များ စီစစ်ခြင်း
struct Student {
    name: String,
    score: f64,
}

let students = vec![
    Student { name: String::from("မောင်"), score: 85.5 },
    Student { name: String::from("မြင့်"), score: 92.0 },
    Student { name: String::from("သိန်း"), score: 78.3 },
    Student { name: String::from("အောင်"), score: 95.7 },
];

// ၈၀ ထက် ကြီးတဲ့ ကျောင်းသားတွေ ရွေးချယ်ခြင်း
let excellent: Vec<&str> = students.iter()
    .filter(|s| s.score > 80.0)
    .map(|s| s.name.as_str())
    .collect();

println!("ထူးချွန်တဲ့ ကျောင်းသားများ: {:?}", excellent);
// ["မောင်", "မြင့်", "အောင်"]
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - အပိတ် ရေးသားခြင်း
```rust
// အပိတ် (closure) သုံးခု ရေးပါ:
// 1. ဂဏန်းတစ်ခုကို ပြန်စ (square) လုပ်ပေးတဲ့ အပိတ်
// 2. စာကြောင်းတစ်ကြောင်းကို uppercase ပြောင်းပေးတဲ့ အပိတ်
// 3. ဂဏန်းနှစ်ခု ပေါင်းပေးတဲ့ အပိတ်
```

### လေ့ကျင့်ခန်း ၂ - ပတ်ဝန်းကျင် Variable ဖမ်းယူခြင်း
```rust
// threshold ဆိုတဲ့ variable ကို ဖမ်းယူပြီး
// Vec<i32> ထဲမှာ threshold ထက် ကြီးတဲ့ ဂဏန်းတွေကို
// filter လုပ်ပေးတဲ့ အပိတ် ရေးပါ
```

### လေ့ကျင့်ခန်း ၃ - Function နှင့် အပိတ် နှိုင်းယှဉ်ခြင်း
```rust
// fn function တစ်ခု ရေးပြီး
// အလားတူလုပ်ဆောင်တဲ့ closure တစ်ခု ရေးပါ
// နှစ်ခုလုံးကို ခေါ်သုံးပြီး ရလဒ် တူ/မတူ စစ်ဆေးပါ
```

## အကျဉ်းချုပ်

- အပိတ် (Closure) ဆိုတာ ပတ်ဝန်းကျင် variable တွေကို ဖမ်းယူနိုင်တဲ့ anonymous function ဖြစ်ပါတယ်
- ဖမ်းယူပုံ သုံးမျိုး ရှိပါတယ်: immutable borrow, mutable borrow, move
- Trait သုံးမျိုး ရှိပါတယ်: `Fn`, `FnMut`, `FnOnce`
- အပိတ် (closure) တွေက type inference ကို အသုံးပြုနိုင်ပါတယ်
- Parameter နှင့် return value အဖြစ် အပိတ်ကို သုံးနိုင်ပါတယ်
