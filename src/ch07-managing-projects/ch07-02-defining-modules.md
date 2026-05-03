# မော်ဂျူး သတ်မှတ်ခြင်း (Defining Modules)

မော်ဂျူး (Module) သည် ကုဒ်ကို အုပ်စုခွဲရန်နှင့် အမည် ထပ်ခြင်း (name collision) ကို ရှောင်ရှားရန် အသုံးပြုသော ယန္တရား ဖြစ်ပါသည်။ မော်ဂျူးများသည် ကုဒ်၏ အမြင်အာရုံ (visibility) ကိုလည်း ထိန်းချုပ်ပါသည်။

## mod keyword ဖြင့် မော်ဂျူး သတ်မှတ်ခြင်း

`mod` keyword ကို အသုံးပြု၍ မော်ဂျူး တစ်ခု သတ်မှတ်နိုင်ပါသည်။

```rust
// မော်ဂျူး တစ်ခု သတ်မှတ်ခြင်း
mod garden {
    // မော်ဂျူး အတွင်းရှိ လုပ်ဆောင်ချက်
    pub fn plant_vegetable() {
        println!("ဟင်းသီးဟင်းရွက် စိုက်ပျိုးခြင်း");
    }

    // မော်ဂျူး အတွင်းရှိ မော်ဂျူး ခွဲ
    mod vegetables {
        pub fn harvest() {
            println!("ဟင်းသီးဟင်းရွက် ရိတ်သိမ်းခြင်း");
        }
    }
}

fn main() {
    // မော်ဂျူးမှ လုပ်ဆောင်ချက်ကို ခေါ်သုံးခြင်း
    garden::plant_vegetable();
}
```

## မော်ဂျူး ဖွဲ့စည်းပုံ

Rust တွင် မော်ဂျူးများကို ဖိုင် စနစ်ဖြင့် စီမံခန့်ခွဲနိုင်ပါသည်။ မော်ဂျူး သတ်မှတ်ချက်သည် ဖိုင် ဖွဲ့စည်းပုံနှင့် ကိုက်ညီရပါမည်။

```
src/
├── main.rs             # အမြစ် မော်ဂျူး
├── garden.rs           # garden မော်ဂျူး
└── garden/
    └── vegetables.rs   # garden::vegetables မော်ဂျူး
```

```rust
// src/main.rs
mod garden;  // garden.rs ဖိုင်ကို ကိုးကားခြင်း

fn main() {
    garden::plant_vegetable();
}
```

```rust
// src/garden.rs
pub mod vegetables;  // garden/vegetables.rs ဖိုင်ကို ကိုးကားခြင်း

pub fn plant_vegetable() {
    println!("ဟင်းသီးဟင်းရွက် စိုက်ပျိုးခြင်း");
}
```

```rust
// src/garden/vegetables.rs
pub fn harvest() {
    println!("ဟင်းသီးဟင်းရွက် ရိတ်သိမ်းခြင်း");
}
```

## အမြင်အာရုံ ထိန်းချုပ်ခြင်း

Rust တွင် မော်ဂျူး အတွင်းရှိ အရာဝတ္ထုများသည် ပုံမှန်အားဖြင့် သီးသန့် (private) ဖြစ်ပါသည်။ `pub` keyword ဖြင့် အများပြည်သူ (public) အဖြစ် သတ်မှတ်နိုင်ပါသည်။

```rust
mod my_module {
    // သီးသန့် လုပ်ဆောင်ချက် (မော်ဂျူး အတွင်းသာ အသုံးပြုနိုင်)
    fn private_function() {
        println!("သီးသန့် လုပ်ဆောင်ချက်");
    }

    // အများပြည်သူ လုပ်ဆောင်ချက် (အပြင်မှ အသုံးပြုနိုင်)
    pub fn public_function() {
        println!("အများပြည်သူ လုပ်ဆောင်ချက်");
        private_function();  // အတွင်းမှ ခေါ်သုံးနိုင်
    }

    // အများပြည်သူ ဖွဲ့စည်းပုံ
    pub struct Breakfast {
        pub toast: String,      // အများပြည်သူ အကွက်
        seasonal_fruit: String, // သီးသန့် အကွက်
    }
}

fn main() {
    my_module::public_function();  // အသုံးပြုနိုင်
    // my_module::private_function();  // အသုံးပြု၍ မရပါ!
}
```

## မော်ဂျူး ထပ်ထည့်ခြင်း (Nested Modules)

မော်ဂျူးများကို ထပ်ထည့် (nest) နိုင်ပါသည်။

```rust
// မော်ဂျူး ထပ်ထည့်ခြင်း
mod restaurant {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("စောင့်ရှောက်စာရင်းတွင် ထည့်ခြင်း");
        }

        fn seat_at_table() {
            println!("စားပွဲတွင် ထိုင်ခြင်း");
        }
    }

    pub mod serving {
        pub fn take_order() {
            println!("အော်ဒါယူခြင်း");
        }

        pub fn serve_order() {
            println!("အော်ဒါ ပို့ဆောင်ခြင်း");
        }

        fn take_payment() {
            println!("ငွေပေးချေခြင်း");
        }
    }
}

fn main() {
    // မော်ဂျူး ထပ်ထည့်ထားသော လမ်းကြောင်းဖြင့် ခေါ်သုံးခြင်း
    restaurant::hosting::add_to_waitlist();
    restaurant::serving::take_order();
}
```

## use keyword ဖြင့် လမ်းကြောင်း တိုခြင်း

ရှည်လျားသော လမ်းကြောင်းများကို `use` keyword ဖြင့် တိုချုံးနိုင်ပါသည်။

```rust
mod restaurant {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("စောင့်ရှောက်စာရင်းတွင် ထည့်ခြင်း");
        }
    }
}

// use ဖြင့် လမ်းကြောင်း တိုခြင်း
use restaurant::hosting;

fn main() {
    hosting::add_to_waitlist();  // တိုတောင်းသော လမ်းကြောင်း
}
```

## လေ့ကျင့်ခန်း

1. မော်ဂျူး နှစ်ခု ပါဝင်သော ပရောဂျက်တစ်ခု ဖန်တီးပါ။ တစ်ခုတွင် လုပ်ဆောင်ချက် ရေးပြီး အခြားတစ်ခုမှ ခေါ်သုံးပါ။
2. `pub` keyword ကို အသုံးပြု၍ မော်ဂျူး တစ်ခုမှ အခြား မော်ဂျူးသို့ ဖွဲ့စည်းပုံ (Struct) တစ်ခု မျှဝေပါ။
3. မော်ဂျူး ထပ်ထည့်ခြင်း (nested module) ကို အသုံးပြု၍ စားသောက်ဆိုင် ပရောဂျက်တစ်ခု ဖန်တီးပါ။
