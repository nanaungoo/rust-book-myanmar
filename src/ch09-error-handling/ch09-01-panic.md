# panic! ဖြင့် ပရိုဂရမ် ရပ်တန့်ခြင်း

ပြန်လည် မရနိုင်သော အမှား (unrecoverable error) ဖြစ်သောအခါ `panic!` macro ကို အသုံးပြု၍ ပရိုဂရမ်ကို ရပ်တန့်နိုင်ပါသည်။ `panic!` သည် ပရိုဂရမ်ကို ချက်ချင်း ရပ်တန့်ပြီး အမှား အကြောင်းကြားချက်ကို ပြသပါသည်။

## panic! အသုံးပြုခြင်း

```rust
fn main() {
    // panic! macro ဖြင့် ပရိုဂရမ် ရပ်တန့်ခြင်း
    panic!("ပရိုဂရမ် ရပ်တန့်ပါပြီ!");
}
```

အထက်ပါ ကုဒ်ကို လုပ်ဆောင်ပါက အောက်ပါ အမှား အကြောင်းကြားချက်ကို ရရှိပါမည်။

```
thread 'main' panicked at 'ပရိုဂရမ် ရပ်တန့်ပါပြီ!', src/main.rs:2:5
```

## မထင်မှတ်ထားသော အမှားများ

တစ်ခါတစ်ရံ ပရိုဂရမ်သည် မထင်မှတ်ထားသော အမှားများ ကြုံတွေ့နိုင်ပါသည်။ ဥပမာ - array အညွှန်း မှားယွင်းခြင်း။

```rust
fn main() {
    let v = vec![1, 2, 3];

    // အညွှန်း မှားယွင်းခြင်း - panic ဖြစ်ပါမည်
    v[99];  // index out of bounds
}
```

ဤကိစ္စတွင် Rust သည် array အပြင်ဘက် ကိုးကားချက်ကို စစ်ဆေးပြီး panic ဖြစ်စေပါသည်။ ၎င်းသည် မသိမသာ ဒေတာ ပျက်စီးခြင်းကို ကာကွယ်ပါသည်။

## RUST_BACKTRACE

`RUST_BACKTRACE` environment variable ကို သတ်မှတ်၍ panic ဖြစ်သောအခါ backtrace ကို ကြည့်ရှုနိုင်ပါသည်။

```bash
# backtrace ပြသရန်
RUST_BACKTRACE=1 cargo run

# အပြည့်အစုံ backtrace ပြသရန်
RUST_BACKTRACE=full cargo run
```

## unwrap() နှင့် expect()

`unwrap()` နှင့် `expect()` သည် `Result` (သို့) `Option` type မှ တန်ဖိုးကို ယူရန် အသုံးပြုပါသည်။ တန်ဖိုး မရှိပါက panic ဖြစ်ပါသည်။

```rust
use std::fs::File;

fn main() {
    // unwrap() - တန်ဖိုး မရှိပါက panic ဖြစ်ပါသည်
    let f = File::open("hello.txt").unwrap();

    // expect() - အမှား အကြောင်းကြားချက် ပြင်ဆင်နိုင်ပါသည်
    let f = File::open("hello.txt").expect("ဖိုင် ဖွင့်၍ မရပါ");
}
```

## ပြန်လည် မရနိုင်သော အမှား ကိုင်တွယ်ခြင်း

ပြန်လည် မရနိုင်သော အမှားများကို ကိုင်တွယ်ရန် နည်းလမ်း အနည်းငယ် ရှိပါသည်။

```rust
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    // match ဖြင့် အမှား ကိုင်တွယ်ခြင်း
    let f = File::open("hello.txt");

    let f = match f {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("ဖိုင် ဖန်တီး၍ မရပါ: {:?}", e),
            },
            other_error => {
                panic!("ဖိုင် ဖွင့်၍ မရပါ: {:?}", other_error)
            }
        },
    };
}
```

## လေ့ကျင့်ခန်း

1. `panic!` macro ဖြင့် မိမိ အမှား အကြောင်းကြားချက်ကို ပြသပါ။
2. `unwrap()` နှင့် `expect()` ၏ ကွာခြားချက်ကို ဥပမာဖြင့် ပြပါ။
3. `RUST_BACKTRACE` ဖြင့် backtrace ကို ကြည့်ပါ။
