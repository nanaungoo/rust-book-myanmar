# အခန်း ၄: ပိုင်ဆိုင်မှု (Ownership)

ပိုင်ဆိုင်မှု (Ownership) သည် Rust ၏ အဓိက feature ဖြစ်ပြီး အခြား programming language များနှင့် ကွဲပြားပါတယ်။ ဒီ feature ကြောင့် Rust သည် garbage collector မလိုဘဲ memory safety ကို အာမခံပေးနိုင်ပါတယ်။

## Ownership Rules

Rust မှာ ownership rules ၃ ခုရှိပါတယ် -

1. Rust မှာ value တိုင်းကို **owner** တစ်ခုရှိပါတယ်
2. Owner တစ်ခုတည်းသာ တစ်ချိန်တည်းမှာ ရှိနိုင်ပါတယ်
3. Owner scope ထဲက ထွက်သွားတဲ့အခါ value ကို **drop** လုပ်ပါတယ်

## Variable Scope

```rust
fn main() {
    {                      // s ဟာ ဒီနေရာမှာ မတည်ရှိသေးပါ
        let s = "hello";   // s ဟာ ဒီနေရာကနေ စတည်ရှိပါတယ်
        println!("{}", s); // s ကို သုံးနိုင်ပါတယ်
    }                      // scope ပြီးဆုံးပြီး s ကို drop လုပ်ပါတယ်
    // println!("{}", s);  // Error! s မတည်ရှိတော့ပါ
}
```

## String Type

`String` type သည် heap မှာ data ကို သိမ်းဆည်းပြီး ပြောင်းလဲနိုင်ပါတယ် -

```rust
fn main() {
    let mut s = String::from("hello");
    s.push_str(", world!");
    println!("{}", s); // "hello, world!"
}
```

## Move

Variable assignment လုပ်တဲ့အခါ ownership ကို **move** လုပ်ပါတယ် -

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 ရဲ့ ownership ကို s2 သို့ move လုပ်ပါတယ်
    
    // println!("{}", s1); // Error! s1 ကို သုံးမရတော့ပါ
    println!("{}", s2); // OK
}
```

ဒါက stack မှာ သိမ်းတဲ့ data တွေနဲ့ ကွဲပြားပါတယ် -

```rust
fn main() {
    let x = 5;
    let y = x; // Copy လုပ်ပါတယ် (move မဟုတ်ပါ)
    
    println!("x = {}, y = {}", x, y); // OK - ၂ ခုလုံး သုံးလို့ရပါတယ်
}
```

## Clone

Deep copy လုပ်ချင်ရင် `clone()` ကို သုံးပါ -

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone(); // deep copy
    
    println!("s1 = {}, s2 = {}", s1, s2); // OK
}
```

## Copy Trait

Stack မှာ သိမ်းတဲ့ types များကို `Copy` trait ရှိပါတယ် -

- ကိန်းဂဏန်းအားလုံး (i32, u32, f64, etc.)
- Boolean (`bool`)
- Character (`char`)
- Tuples (Copy types များသာ)

## Ownership နှင့် Functions

Function ကို value ပေးတဲ့အခါ ownership ကို move လုပ်ပါတယ် -

```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s); // s ရဲ့ ownership ကို function ထဲကို move လုပ်ပါတယ်
    // println!("{}", s); // Error! s ကို သုံးမရတော့ပါ
    
    let x = 5;
    makes_copy(x); // x ကို copy လုပ်ပါတယ်
    println!("{}", x); // OK
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
} // some_string ကို drop လုပ်ပါတယ်

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
} // some_integer ကို drop လုပ်ပါတယ်
```

## Return Values နှင့် Ownership

Function က value ပြန်တဲ့အခါ ownership ကို ပြန်ပေးပါတယ် -

```rust
fn main() {
    let s1 = gives_ownership();        // ownership ကို ပြန်ပေးပါတယ်
    let s2 = String::from("hello");    // s2 ကို ဖန်တီးပါတယ်
    let s3 = takes_and_gives_back(s2); // s2 ကို ယူပြီး ownership ပြန်ပေးပါတယ်
    
    println!("s1={}, s3={}", s1, s3);
}

fn gives_ownership() -> String {
    String::from("hello")
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string
}
```

---

## လေ့ကျင့်ခန်း

1. Move ဖြစ်ပုံကို စမ်းကြည့်ပါ
2. `clone()` ဖြင့် deep copy လုပ်ကြည့်ပါ
3. Function ကို String ပေးပြီး ownership ဘယ်လို move ဖြစ်တယ်ဆိုတာ ကြည့်ပါ
4. Return value ဖြင့် ownership ဘယ်လိုပြန်ပေးတယ်ဆိုတာ လေ့လာပါ

ဆက်လက်ဖတ်ရှုပါ → [ကိုးကားခြင်းနှင့် ချေးယူခြင်း](ch04-02-references-borrowing.md)
