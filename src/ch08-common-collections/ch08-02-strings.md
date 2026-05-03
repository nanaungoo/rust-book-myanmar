# စာတန်း (Strings)

Rust တွင် စာတန်း (String) သည် ရှုပ်ထွေးသော အကြောင်းအရာ ဖြစ်ပါသည်။ Rust တွင် စာတန်း အမျိုးအစား နှစ်မျိုး ရှိပါသည်။

1. **`String`** - heap တွင် သိမ်းဆည်းပြီး ပြောင်းလဲနိုင်သော စာတန်း
2. **`&str`** - စာတန်း အပိုင်းအစကို ကိုးကားသော ကိုးကားချက်

## String ဖန်တီးခြင်း

```rust
// String အသစ် ဖန်တီးခြင်း
let s1 = String::new();

// တန်ဖိုးဖြင့် String ဖန်တီးခြင်း
let s2 = String::from("မင်္ဂလာပါ");

// to_string() ဖြင့် String ဖန်တီးခြင်း
let s3 = "ကြိုဆိုပါသည်".to_string();

println!("{}", s2);  // မင်္ဂလာပါ
println!("{}", s3);  // ကြိုဆိုပါသည်
```

## စာတန်း ပေါင်းခြင်း

```rust
// push_str ဖြင့် စာတန်း ပေါင်းခြင်း
let mut s1 = String::from("မင်္ဂလာ");
s1.push_str(" ပါ");
println!("{}", s1);  // မင်္ဂလာ ပါ

// push ဖြင့် စာလုံး တစ်လုံး ထည့်ခြင်း
let mut s2 = String::from("မင်္ဂလာ");
s2.push('ာ');
println!("{}", s2);  // မင်္ဂလာာ

// + operator ဖြင့် ပေါင်းခြင်း
let s3 = String::from("မင်္ဂလာ");
let s4 = String::from(" ပါ");
let s5 = s3 + &s4;  // s3 ကို ယူပြီး s4 ကို ကိုးကားခြင်း
println!("{}", s5);  // မင်္ဂလာ ပါ

// format! macro ဖြင့် ပေါင်းခြင်း
let s6 = String::from("မင်္ဂလာ");
let s7 = String::from("ပါ");
let s8 = format!("{} {}", s6, s7);
println!("{}", s8);  // မင်္ဂလာ ပါ
```

## စာတန်း အညွှန်း

Rust တွင် စာတန်းကို အညွှန်းဖြင့် တိုက်ရိုက် ဖတ်၍ မရပါ။ ၎င်းသည် UTF-8 encoding ကြောင့် ဖြစ်ပါသည်။

```rust
let hello = "မင်္ဂလာပါ";

// ဤကုဒ်သည် panic ဖြစ်ပါမည်
// let first = &hello[0];  // Error!

// bytes ဖြင့် ဖတ်ခြင်း
for b in "မင်္ဂလာ".bytes() {
    println!("{}", b);
}

// chars ဖြင့် ဖတ်ခြင်း
for c in "မင်္ဂလာ".chars() {
    println!("{}", c);
}
```

## စာတန်း လုပ်ဆောင်ချက်များ

```rust
let s = String::from("မင်္ဂလာပါ ကမ္ဘာ");

// အရွယ်အစား
println!("အရွယ်အစား: {}", s.len());  // byte အရေအတွက်

// စာလုံး အရေအတွက်
println!("စာလုံး: {}", s.chars().count());

// ပါဝင်မှု စစ်ဆေးခြင်း
println!("'ပါ' ပါဝင်သလား: {}", s.contains("ပါ"));  // true

// စတင်ခြင်း စစ်ဆေးခြင်း
println!("'မင်္ဂလာ' ဖြင့် စတင်သလား: {}", s.starts_with("မင်္ဂလာ"));  // true

// အဆုံးသတ် စစ်ဆေးခြင်း
println!("'ကမ္ဘာ' ဖြင့် ဆုံးသလား: {}", s.ends_with("ကမ္ဘာ"));  // true

// အစားထိုးခြင်း
let new_s = s.replace("ကမ္ဘာ", "မြန်မာ");
println!("{}", new_s);  // မင်္ဂလာပါ မြန်မာ

// အပိုင်းခွဲခြင်း
let parts: Vec<&str> = s.split(' ').collect();
println!("{:?}", parts);  // ["မင်္ဂလာပါ", "ကမ္ဘာ"]
```

## စာတန်း slice

```rust
let s = String::from("မင်္ဂလာပါ");

// slice ယူခြင်း - byte အညွှန်းကို အသုံးပြုရပါမည်
let slice = &s[0..12];  // "မင်္ဂလာ" (12 bytes)
println!("{}", slice);

// စာလုံး အလိုက် slice ယူခြင်း
let chars: Vec<char> = s.chars().collect();
let slice: String = chars[0..4].iter().collect();
println!("{}", slice);  // မင်္ဂလာ
```

## &str နှင့် String ကွာခြားချက်

```rust
// &str - စာတန်း အပိုင်းအစ ကိုးကားချက် (immutable)
let s1: &str = "မင်္ဂလာပါ";

// String - heap တွင် သိမ်းဆည်းသော စာတန်း (mutable)
let mut s2: String = String::from("မင်္ဂလာပါ");
s2.push_str(" ကမ္ဘာ");

// &str ကို String သို့ ပြောင်းခြင်း
let s3: String = s1.to_string();

// String ကို &str သို့ ပြောင်းခြင်း
let s4: &str = &s2;
```

## လေ့ကျင့်ခန်း

1. စာတန်း နှစ်ခုကို ပေါင်းပြီး ရလဒ်ကို ပုံနှိပ်ပါ။
2. စာတန်းတစ်ခုတွင် သတ်မှတ်ထားသော စာလုံး ပါဝင်မှုကို စစ်ဆေးပါ။
3. စာတန်းတစ်ခုကို စာလုံး အလိုက် ဖြတ်သန်းပြီး စာလုံး အရေအတွက်ကို တွက်ချက်ပါ။
