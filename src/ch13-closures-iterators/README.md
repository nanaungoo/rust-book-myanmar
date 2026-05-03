# အခန်း ၁၃ - အပိတ် (Closures) နှင့် ထပ်ကိန်း (Iterators)

Rust ဘာသာစကားရဲ့ အင်အားကြီးမားတဲ့ feature နှစ်ခုဖြစ်တဲ့ **အပိတ် (Closures)** နှင့် **ထပ်ကိန်း (Iterators)** တို့ကို လေ့လာကြမှာ ဖြစ်ပါတယ်။ ဒီ feature တွေက functional programming style နဲ့ Rust မှာ ရေးသားနိုင်စေပါတယ်။

## ဤအခန်းတွင် လေ့လာရမည့်အရာများ

- **အပိတ် (Closures)** - ပတ်ဝန်းကျင် variable တွေကို ဖမ်းယူနိုင်တဲ့ anonymous function များ
- **ထပ်ကိန်း (Iterators)** - element စုစည်းမှုတွေကို တစ်ခုချင်းစီ လုပ်ဆောင်ပေးတဲ့ pattern

## အပိတ် (Closures) ဆိုတာ ဘာလဲ?

အပိတ် (Closure) ဆိုတာ ပတ်ဝန်းကျင် (environment) ထဲက variable တွေကို **ဖမ်းယူ (capture)** လုပ်နိုင်တဲ့ anonymous function တစ်ခု ဖြစ်ပါတယ်။ Function တွေနဲ့ မတူတဲ့အချက်က ပတ်ဝန်းကျင်က variable တွေကို reference ယူပြီး သုံးနိုင်တာပါ။

```rust
// အပိတ် (Closure) ဥပမာ
let name = String::from("Rust Myanmar");

// ပတ်ဝန်းကျင်က name variable ကို ဖမ်းယူထားတဲ့ အပိတ်
let greet = || {
    println!("မင်္ဂလာပါ, {}!", name);
};

greet(); // "မင်္ဂလာပါ, Rust Myanmar!" ကို print ထုတ်ပေးမှာ ဖြစ်ပါတယ်
```

## ထပ်ကိန်း (Iterators) ဆိုတာ ဘာလဲ?

ထပ်ကိန်း (Iterator) ဆိုတ� element စုစည်းမှု (collection) ထဲက item တွေကို တစ်ခုချင်းစီ စီစစ်ပေးတဲ့ pattern တစ်ခု ဖြစ်ပါတယ်။ Rust မှာ `Iterator` trait က ဒီကိစ္စကို ကိုင်တွယ်ပေးပါတယ်။

```rust
// ထပ်ကိန်း (Iterator) ဥပမာ
let numbers = vec![1, 2, 3, 4, 5];

// ထပ်ကိန်း ဖန်တီးပြီး map သုံးခြင်း
let doubled: Vec<i32> = numbers.iter()
    .map(|x| x * 2)  // တစ်ခုချင်းစီကို ၂ နဲ့ မြှောက်
    .collect();        // ရလဒ်ကို Vec အဖြစ် စုစည်း

println!("{:?}", doubled); // [2, 4, 6, 8, 10]
```

## အပိတ် နှင့် ထပ်ကိန်း ပေါင်းစပ်သုံးခြင်း

ဒီ feature နှစ်ခုကို ပေါင်းစပ်သုံးတဲ့အခါ ကုဒ်က ပိုပြီး concise ဖြစ်ပြီး ဖတ်ရလွယ်ကူပါတယ်။

```rust
// အပိတ် နှင့် ထပ်ကိန်း ပေါင်းစပ်သုံးခြင်း
let words = vec!["hello", "world", "rust", "is", "great"];

// ၃ စာလုံးထက် ရှည်တဲ့ စာလုံးတွေကို filter လုပ်ပြီး uppercase ပြောင်းခြင်း
let result: Vec<String> = words.iter()
    .filter(|w| w.len() > 3)      // ၃ ထက် ရှည်တာတွေ ရွေး
    .map(|w| w.to_uppercase())     // uppercase ပြောင်း
    .collect();                     // စုစည်း

println!("{:?}", result); // ["HELLO", "WORLD", "RUST", "GREAT"]
```

## လေ့ကျင့်ခန်းများ

1. အပိတ် (closure) တစ်ခု ရေးပါ။ ဂဏန်းတစ်ခုကို input ယူပြီး ထပ်တိုး (increment) လုပ်ပါ
2. `vec![10, 20, 30, 40, 50]` ကနေ စပြီး filter နှင့် map သုံးပြီး ၃၀ ထက် ကြီးတဲ့ ဂဏန်းတွေရဲ့ စုစုပေါင်းကို တွက်ချက်ပါ
3. စာကြောင်းတစ်ကြောင်းထဲမှာ ပါတဲ့ စာလုံးအရေအတွက်ကို ထပ်ကိန်း (iterator) သုံးပြီး ရေတွက်ပါ

## နောက်အခန်း

- [ch13-01-closures.md](ch13-01-closures.md) - အပိတ် (Closures) အသေးစိတ်
- [ch13-02-iterators.md](ch13-02-iterators.md) - ထပ်ကိန်း (Iterators) အသေးစိတ်
