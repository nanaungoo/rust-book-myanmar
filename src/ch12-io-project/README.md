# အခန်း ၁၂: IO Project - minigrep

ဒီအခန်းမှာ ယခင်အခန်းတွေမှာ သင်ယူခဲ့တဲ့ concept တွေကို ပေါင်းပြီး **minigrep** ဆိုတဲ့ command line tool တစ်ခု ရေးပါမည်။

ဒီ tool က file ထဲမှာ text ရှာပေးတဲ့ `grep` command လိုမျိုး အလုပ်လုပ်ပါတယ်။

## ရည်ရွယ်ချက်

```bash
# ဒီ command က poem.txt ထဲမှာ "frog" ဆိုတဲ့စာလုံး ပါတဲ့ စာကြောင်းတွေကို ရှာပေးပါတယ်
minigrep frog poem.txt

# case-insensitive ရှာခြင်း
CASE_INSENSITIVE=1 minigrep frog poem.txt
```

## Project ဖန်တီးခြင်း

```bash
cargo new minigrep
cd minigrep
```

## main.rs

```rust
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("သုံးပုံ: {} <ရှာရန်စာ> <ဖိုင်အမည်>", args[0]);
        process::exit(1);
    }

    let query = &args[1];
    let filename = &args[2];

    let case_sensitive = env::var("CASE_INSENSITIVE").is_err();

    let contents = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("ဖိုင်ဖတ်လို့မရ: {}", err);
        process::exit(1);
    });

    let results = if case_sensitive {
        search(query, &contents)
    } else {
        search_case_insensitive(query, &contents)
    };

    if results.is_empty() {
        println!("'{}' ကို ရှာမတွေ့ပါ", query);
    } else {
        for line in results {
            println!("{}", line);
        }
    }
}

// case-sensitive ရှာခြင်း
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

// case-insensitive ရှာခြင်း
fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn test_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
```

## သင်ယူချက်များ

ဒီ project မှာ အောက်ပါ concepts တွေကို အသုံးပြုထားပါတယ်:

- **Ownership နှင့် Borrowing**: data ကို reference ဖြင့် ဖတ်ခြင်း
- **Lifetimes**: reference တွေ valid ဖြစ်နေကြောင်း သက်သေပြခြင်း
- **Error Handling**: `unwrap_or_else` ဖြင့် error manage လုပ်ခြင်း
- **Testing**: unit tests ဖြင့် logic စစ်ဆေးခြင်း
- **Iterators**: `lines()`, `filter()`, `collect()` ဖြင့် data process လုပ်ခြင်း

## လေ့ကျင့်ခန်း

1. minigrep ကို run ကြည့်ပါ
2. test တွေ ထပ်ထည့်ပါ
3. line number ပြတဲ့ feature ထည့်ပါ
