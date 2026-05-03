# ဟက်ရှ်မြေပုံ (HashMaps)

`HashMap<K, V>` သည် သော့ (key) နှင့် တန်ဖိုး (value) တွဲများကို သိမ်းဆည်းသော စုစည်းမှု ဖြစ်ပါသည်။ ၎င်းသည် အခြား ဘာသာစကားများရှိ dictionary (သို့) map နှင့် ဆင်တူပါသည်။

## ဟက်ရှ်မြေပုံ ဖန်တီးခြင်း

```rust
use std::collections::HashMap;

// HashMap အသစ် ဖန်တီးခြင်း
let mut scores: HashMap<String, i32> = HashMap::new();

// သော့-တန်ဖိုး တွဲများ ထည့်ခြင်း
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

println!("{:?}", scores);
```

## ဟက်ရှ်မြေပုံမှ တန်ဖိုး ဖတ်ခြင်း

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

// get() ဖြင့် ဖတ်ခြင်း
let team_name = String::from("Blue");
let score = scores.get(&team_name);

match score {
    Some(s) => println!("Blue အသင်း၏ အမှတ်: {}", s),
    None => println!("အသင်း မတွေ့ပါ"),
}

// ပါဝင်မှု စစ်ဆေးခြင်း
if scores.contains_key("Blue") {
    println!("Blue အသင်း ရှိပါသည်");
}
```

## ဟက်ရှ်မြေပုံတွင် ထပ်ကိန်း (Iteration)

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);
scores.insert(String::from("Red"), 30);

// သော့-တန်ဖိုး တွဲများကို ဖြတ်သန်းခြင်း
for (key, value) in &scores {
    println!("{}: {}", key, value);
}
```

## ဟက်ရှ်မြေပုံ အပ်ဒိတ်ခြင်း

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

// တန်ဖိုး အပ်ဒိတ်ခြင်း
scores.insert(String::from("Blue"), 25);  // ဟောင်းကို အစားထိုးခြင်း
println!("{:?}", scores);

// တန်ဖိုး မရှိမှသာ ထည့်ခြင်း
scores.entry(String::from("Blue")).or_insert(50);  // Blue ရှိပြီးသားဖြစ်သောကြောင့် မပြောင်းပါ
scores.entry(String::from("Green")).or_insert(30);  // Green မရှိသေးသောကြောင့် ထည့်ပါသည်
println!("{:?}", scores);

// ဟောင်းတန်ဖိုးအပေါ် အခြေခံ၍ အပ်ဒိတ်ခြင်း
let text = "hello world wonderful world";
let mut map = HashMap::new();

for word in text.split_whitespace() {
    // စာလုံး ရှိပြီးသားဆိုပါက တန်ဖိုးကို တိုးခြင်း၊ မရှိပါက 1 ထည့်ခြင်း
    let count = map.entry(word).or_insert(0);
    *count += 1;
}
println!("{:?}", map);  // {"hello": 1, "world": 2, "wonderful": 1}
```

## ဟက်ရှ်မြေပုံ ဖျက်ခြင်း

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);
scores.insert(String::from("Red"), 30);

// သော့ဖြင့် ဖျက်ခြင်း
scores.remove("Yellow");
println!("ဖျက်ပြီး: {:?}", scores);
```

## ဟက်ရှ်မြေပုံ လုပ်ဆောင်ချက်များ

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

// အရွယ်အစား
println!("အရွယ်အစား: {}", scores.len());  // 2

// ဗလာ စစ်ဆေးခြင်း
println!("ဗလာလား: {}", scores.is_empty());  // false

// သော့များ
for key in scores.keys() {
    println!("သော့: {}", key);
}

// တန်ဖိုးများ
for value in scores.values() {
    println!("တန်ဖိုး: {}", value);
}
```

## လေ့ကျင့်ခန်း

1. ကျောင်းသား အမည်နှင့် အမှတ် သိမ်းဆည်းသော ဟက်ရှ်မြေပုံတစ်ခု ဖန်တီးပြီး ပျမ်းမျှ အမှတ်ကို တွက်ချက်ပါ။
2. စာတန်းတစ်ခုတွင် စာလုံး တစ်လုံးချင်းစီ၏ ပေါ်လာသော အကြိမ် အရေအတွက်ကို တွက်ချက်ပါ။
3. ဟက်ရှ်မြေပုံ နှစ်ခုကို ပေါင်းစပ်ပါ (တန်ဖိုးများကို ပေါင်းခြင်း)။
