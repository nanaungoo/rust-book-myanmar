# သက်တမ်း သတ်မှတ်ချက်များ (Lifetime Syntax)

**သက်တမ်း (Lifetime)** ဆိုတ� reference တစ်ခု ဘယ်လောက်ကြာ valid ဖြစ်နေသလဲဆိုတာ ပြပါတယ်။ Rust compiler က reference တွေ dangling ဖြစ်မသွားအောင် lifetime တွေကို စစ်ဆေးပါတယ်။

## Lifetime ဘာကြောင့် လိုအပ်သလဲ

```rust
// ❌ ဒီ code compile ဖြစ်မှာ မဟုတ်ပါဘူး
// fn longest(x: &str, y: &str) -> &str {
//     if x.len() > y.len() { x } else { y }
// }

// ✅ lifetime annotation 'a ထည့်ပြီး ရေးရပါတယ်
// 'a က x နှင့် y နှစ်ခုလုံးရဲ့ lifetime ကို represent လုပ်ပါတယ်
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let string1 = String::from("ရှည်လျားတဲ့ စာကြောင်း");
    let result;

    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("ရှည်တာ: {}", result);
    }

    // string2 ထွက်သွားပြီဖြစ်လို့ result ကို ဒီမှာ သုံးလို့မရပါဘူး
}
```

## Struct တွင် Lifetime

```rust
// struct မှာ reference ထည့်ချင်ရင် lifetime သတ်မှတ်ရပါတယ်
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    // method မှာ lifetime rule
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("အာရုံစိုက်ပါ: {}", announcement);
        self.part
    }
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        first_sentence = ImportantExcerpt {
            part: &novel[..i],
        };
    }
    println!("အပိုင်း: {}", first_sentence.part);
}
```

## Lifetime Rules (သက်တမ်း စည်းမျဉ်းများ)

1. **တစ်ခုတည်းသော reference**: parameter တစ်ခုတည်းဆိုရင် lifetime သတ်မှတ်စရာ မလိုပါ
2. **method များ**: `&self` ရဲ့ lifetime က return value ရဲ့ lifetime ဖြစ်ပါတယ်
3. **`'static`**: program တစ်ခုလုံး ကြာရှည် valid ဖြစ်တဲ့ reference

```rust
// 'static lifetime - program တစ်ခုလုံး valid
let s: &'static str = "ဒီစာကြောင်းက program တစ်ခုလုံး ရှိနေမှာပါ";
```

## လေ့ကျင့်ခန်း

1. lifetime annotation ပါတဲ့ `first_word` function ရေးပါ
2. reference field ပါတဲ့ `Excerpt` struct ရေးပြီး method implement လုပ်ပါ
3. `'static` lifetime သုံးတဲ့ example ရေးပါ
