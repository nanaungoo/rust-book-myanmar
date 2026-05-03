# Result ဖြင့် အမှား ကိုင်တွယ်ခြင်း

ပြန်လည် ရနိုင်သော အမှား (recoverable error) များကို `Result<T, E>` type ဖြင့် ကိုင်တွယ်နိုင်ပါသည်။ `Result` သည် enum တစ်ခု ဖြစ်ပြီး ကိစ္စရပ် နှစ်ခု ပါဝင်ပါသည်။

1. **`Ok(T)`** - အောင်မြင်သော ရလဒ်
2. **`Err(E)`** - အမှား ရလဒ်

## Result type

```rust
// Result type ကို သတ်မှတ်ခြင်း
enum Result<T, E> {
    Ok(T),   // အောင်မြင်သော တန်ဖိုး
    Err(E),  // အမှား တန်ဖိုး
}
```

## Result အသုံးပြုခြင်း

```rust
use std::fs::File;

fn main() {
    // File::open သည် Result<File, io::Error> ကို ပြန်ပေးပါသည်
    let f = File::open("hello.txt");

    // match ဖြင့် ကိုင်တွယ်ခြင်း
    let f = match f {
        Ok(file) => {
            println!("ဖိုင် ဖွင့်ပြီးပါပြီ");
            file
        }
        Err(error) => {
            println!("အမှား: {}", error);
            return;
        }
    };
}
```

## ? operator

`?` operator သည် `Result` type ကို ကိုင်တွယ်ရန် အတိုချုံး နည်းလမ်း ဖြစ်ပါသည်။ ၎င်းသည် အမှား ဖြစ်ပါက လုပ်ဆောင်ချက်မှ ချက်ချင်း ပြန်ပေးပါသည်။

```rust
use std::fs::File;
use std::io::{self, Read};

// ? operator ဖြင့် ဖိုင် ဖတ်ခြင်း
fn read_username_from_file() -> Result<String, io::Error> {
    let mut s = String::new();
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}

// ပိုမို တိုတောင်းသော နည်းလမ်း
fn read_username_from_file_short() -> Result<String, io::Error> {
    std::fs::read_to_string("hello.txt")
}
```

## Option နှင့် Result နှိုင်းယှဉ်ခြင်း

```rust
// Option - တန်ဖိုး ရှိ (သို့) မရှိ
let some_number: Option<i32> = Some(5);
let no_number: Option<i32> = None;

// Result - အောင်မြင် (သို့) အမှား
let ok_value: Result<i32, String> = Ok(5);
let err_value: Result<i32, String> = Err(String::from("အမှား"));
```

## အမှား ကိုင်တွယ်ခြင်း နည်းလမ်းများ

```rust
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    // match ဖြင့် ကိုင်တွယ်ခြင်း
    let f = File::open("hello.txt");
    let f = match f {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                println!("ဖိုင် မတွေ့ပါ");
                return;
            }
            _ => {
                println!("အမှား: {}", error);
                return;
            }
        },
    };

    // unwrap_or_else ဖြင့် ကိုင်တွယ်ခြင်း
    let f = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap()
        } else {
            panic!("အမှား: {}", error);
        }
    });
}
```

## လေ့ကျင့်ခန်း

1. `Result` type ဖြင့် ဖိုင် ဖတ်ခြင်းကို ကိုင်တွယ်ပါ။
2. `?` operator ဖြင့် လုပ်ဆောင်ချက် တစ်ခု ရေးပါ။
3. `unwrap_or_else` ဖြင့် အမှား ကိုင်တွယ်ခြင်းကို ဥပမာဖြင့် ပြပါ။
