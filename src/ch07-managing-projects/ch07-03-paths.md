# လမ်းကြောင်းများ (Paths)

Rust တွင် မော်ဂျူး အတွင်းရှိ အရာဝတ္ထုများကို ရည်ညွှန်းရန် လမ်းကြောင်း (Path) များကို အသုံးပြုပါသည်။ လမ်းကြောင်း နှစ်မျိုး ရှိပါသည်။

1. **အပြည့်အစုံ လမ်းကြောင်း (Absolute Path)** - အမြစ် (root) မှ စတင်သော လမ်းကြောင်း
2. **ဆွေမျိုး လမ်းကြောင်း (Relative Path)** - လက်ရှိ မော်ဂျူးမှ စတင်သော လမ်းကြောင်း

## လမ်းကြောင်း အမျိုးအစားများ

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("စောင့်ရှောက်စာရင်းတွင် ထည့်ခြင်း");
        }
    }
}

pub fn eat_at_restaurant() {
    // အပြည့်အစုံ လမ်းကြောင်း (Absolute Path)
    // crate မှ စတင်သော လမ်းကြောင်း
    crate::front_of_house::hosting::add_to_waitlist();

    // ဆွေမျိုး လမ်းကြောင်း (Relative Path)
    // လက်ရှိ မော်ဂျူးမှ စတင်သော လမ်းကြောင်း
    front_of_house::hosting::add_to_waitlist();
}
```

## super keyword ဖြင့် မိဘ မော်ဂျူးသို့ ရောက်ရှိခြင်း

`super` keyword ကို အသုံးပြု၍ မိဘ မော်ဂျူး (parent module) သို့ ရောက်ရှိနိုင်ပါသည်။ ၎င်းသည် ဖိုင် စနစ်တွင် `..` ဖြင့် မိဘ ဖိုင်တွဲသို့ သွားခြင်းနှင့် ဆင်တူပါသည်။

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("စောင့်ရှောက်စာရင်းတွင် ထည့်ခြင်း");
        }
    }
}

mod back_of_house {
    // မိဘ မော်ဂျူးမှ လုပ်ဆောင်ချက်ကို ခေါ်သုံးခြင်း
    pub fn cook_order() {
        super::front_of_house::hosting::add_to_waitlist();
        println!("အစားအစာ ချက်ပြုတ်ခြင်း");
    }
}
```

## ဖွဲ့စည်းပုံများတွင် အမြင်အာရုံ

ဖွဲ့စည်းပုံ (Struct) တစ်ခုကို `pub` ဖြင့် ကြေညာသော်လည်း ၎င်း၏ အကွက်များ (fields) သည် သီးသန့် ဖြစ်နေဆဲ ဖြစ်ပါသည်။ အကွက်များကိုလည်း `pub` ဖြင့် သတ်မှတ်ရပါမည်။

```rust
mod back_of_house {
    // အများပြည်သူ ဖွဲ့စည်းပုံ
    pub struct Breakfast {
        pub toast: String,          // အများပြည်သူ အကွက်
        seasonal_fruit: String,     // သီးသန့် အကွက်
    }

    impl Breakfast {
        // အများပြည်သူ ဖန်တီးသူ လုပ်ဆောင်ချက်
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from(" peach"),
            }
        }
    }
}

pub fn eat_at_restaurant() {
    // အများပြည်သူ ဖွဲ့စည်းပုံကို အသုံးပြုခြင်း
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    println!("ကျွန်တော် {} မုန့်လိုချင်ပါသည်", meal.toast);

    // meal.seasonal_fruit ကို အသုံးပြု၍ မရပါ!
    // ၎င်းသည် သီးသန့် အကွက် ဖြစ်သောကြောင့်
}
```

## အမျိုးအစားခွဲများတွင် အမြင်အာရုံ

အမျိုးအစားခွဲ (Enum) ကို `pub` ဖြင့် ကြေညာပါက ၎င်း၏ ကိစ္စရပ်များ (variants) သည်လည်း အလိုအလျောက် အများပြည်သူ ဖြစ်ပါသည်။

```rust
mod back_of_house {
    // အများပြည်သူ အမျိုးအစားခွဲ
    // ကိစ္စရပ်များသည် အလိုအလျောက် အများပြည်သူ ဖြစ်ပါသည်
    pub enum Appetizer {
        Soup,
        Salad,
    }
}

pub fn eat_at_restaurant() {
    let order1 = back_of_house::Appetizer::Soup;
    let order2 = back_of_house::Appetizer::Salad;
}
```

## use keyword ဖြင့် လမ်းကြောင်း တိုခြင်း

`use` keyword ကို အသုံးပြု၍ ရှည်လျားသော လမ်းကြောင်းများကို တိုချုံးနိုင်ပါသည်။

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("စောင့်ရှောက်စာရင်းတွင် ထည့်ခြင်း");
        }
    }
}

// use ဖြင့် လမ်းကြောင်း တိုခြင်း
use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();  // တိုတောင်းသော လမ်းကြောင်း
}
```

## as keyword ဖြင့် အမည်ပြောင်းခြင်း

`as` keyword ကို အသုံးပြု၍ `use` ဖြင့် ယူသော အမည်ကို ပြောင်းလဲနိုင်ပါသည်။

```rust
use std::fmt::Result;
use std::io::Result as IoResult;  // အမည်ပြောင်းခြင်း

fn function1() -> Result {
    Ok(())
}

fn function2() -> IoResult<()> {
    Ok(())
}
```

## အများပြည်သူ ပြန်တင်ခြင်း (Re-exporting)

`pub use` ကို အသုံးပြု၍ မော်ဂျူး တစ်ခုမှ အခြား မော်ဂျူးသို့ အများပြည်သူ ပြန်တင် (re-export) နိုင်ပါသည်။

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("စောင့်ရှောက်စာရင်းတွင် ထည့်ခြင်း");
        }
    }
}

// အများပြည်သူ ပြန်တင်ခြင်း
pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

## လေ့ကျင့်ခန်း

1. မော်ဂျူး နှစ်ခု ဖန်တီးပြီး `super` keyword ဖြင့် မိဘ မော်ဂျူးမှ လုပ်ဆောင်ချက်ကို ခေါ်သုံးပါ။
2. `pub use` ကို အသုံးပြု၍ မော်ဂျူး တစ်ခုမှ အခြား မော်ဂျူးသို့ လုပ်ဆောင်ချက် ပြန်တင်ပါ။
3. ဖွဲ့စည်းပုံ (Struct) တစ်ခု ဖန်တီးပြီး အကွက် အချို့ကို အများပြည်သူ အဖြစ် သတ်မှတ်ပါ။
