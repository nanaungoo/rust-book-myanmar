# ကိုးကားခြင်းနှင့် ချေးယူခြင်း (References and Borrowing)

Ownership ကို function ထဲကို ပေးချင်ပေမယ့် ပြန်လည် လိုချင်တဲ့အခါ reference ကို အသုံးပြုပါတယ်။ Reference က data ကို ကိုးကားပြပေမယ့် ownership မယူပါ။

## Reference ဖန်တီးခြင်း

`&` operator ဖြင့် reference ကို ဖန်တီးပါတယ် -

```rust
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1); // reference ပေးပါတယ်
    println!("The length of '{}' is {}.", s1, len); // s1 ကို သုံးလို့ရပါတယ်
}

fn calculate_length(s: &String) -> usize { // s သည် String ရဲ့ reference
    s.len()
} // s ကို drop မလုပ်ပါ (ownership မယူလို့)
```

ဒီ process ကို **borrowing** (ချေးယူခြင်း) လို့ ခေါ်ပါတယ်။

## Mutable Reference

Data ကို ပြောင်းလဲချင်ရင် `&mut` ကို သုံးပါ -

```rust
fn main() {
    let mut s = String::from("hello");
    change(&mut s);
    println!("{}", s); // "hello, world"
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

## Borrowing Rules

Rust မှာ borrowing rules ရှိပါတယ် -

1. တစ်ချိန်တည်းမှာ **mutable reference တစ်ခု** သို့မဟုတ် **immutable references အများကြီး** ရှိနိုင်ပါတယ်
2. Reference များသည် အမြဲတမ်း **valid** ဖြစ်ရပါမယ်

```rust
fn main() {
    let mut s = String::from("hello");
    
    let r1 = &s; // OK
    let r2 = &s; // OK
    // let r3 = &mut s; // Error! immutable reference ရှိနေချိန်မှာ mutable reference မလုပ်နိုင်ပါ
    
    println!("{} and {}", r1, r2);
    
    // r1 နှင့် r2 ကို နောက်ဆုံးအကြိမ် သုံးပြီးနောက်မှာ mutable reference လုပ်လို့ရပါတယ်
    let r3 = &mut s; // OK
    println!("{}", r3);
}
```

## Dangling Reference

Reference ကို ဖန်တီးပြီး data ကို drop လုပ်လိုက်ရင် dangling reference ဖြစ်ပါတယ် -

```rust
fn main() {
    // let reference_to_nothing = dangle(); // Error!
}

// fn dangle() -> &String { // Error!
//     let s = String::from("hello");
//     &s // s ကို drop လုပ်ပြီး reference ပြန်ပေးပါတယ်
// }

fn no_dangle() -> String {
    let s = String::from("hello");
    s // ownership ကို ပြန်ပေးပါတယ်
}
```

## Reference Rules အကျဉ်းချုပ်

- တစ်ချိန်တည်းမှာ `&mut T` တစ်ခု သို့မဟုတ် `&T` အများကြီး
- Reference များသည် အမြဲတမ်း valid ဖြစ်ရပါမယ်

---

## လေ့ကျင့်ခန်း

1. Function ကို reference ပေးပြီး data ကို မဆုံးရှုံးအောင် လုပ်ကြည့်ပါ
2. Mutable reference ဖြင့် data ကို ပြောင်းလဲကြည့်ပါ
3. Borrowing rules ချိုးဖောက်ကြည့်ပါ (error ဘယ်လိုဖြစ်တယ် ကြည့်ပါ)

ဆက်လက်ဖတ်ရှုပါ → [Slices](ch04-03-slices.md)
