# လက္ခဏာများ (Traits)

**လက္ခဏာ (Trait)** ဆိုတ� type တစ်ခုမှာ ရှိရမယ့် behavior တွေကို သတ်မှတ်ပေးတဲ့ နည်းလမ်းပါ။ interface နဲ့ ဆင်တူပါတယ်။

## Trait သတ်မှတ်ခြင်း

```rust
// Summary trait ကို သတ်မှတ်ပါတယ်
// summarize() method ကို implement လုပ်ရမယ်
pub trait Summary {
    fn summarize(&self) -> String;

    // default implementation ရေးနိုင်ပါတယ်
    fn summarize_author(&self) -> String;

    // default method
    fn preview(&self) -> String {
        format!("(ထပ်ဖတ်ရန်: {}...)", self.summarize_author())
    }
}

struct NewsArticle {
    title: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
}

// NewsArticle အတွက် Summary trait ကို implement လုပ်ခြင်း
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, စာရေးဆရာ - {}", self.title, self.author)
    }

    fn summarize_author(&self) -> String {
        format!("@{}", self.author)
    }
}

// Tweet အတွက် Summary trait ကို implement လုပ်ခြင်း
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }

    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

fn main() {
    let tweet = Tweet {
        username: String::from("myanmar_dev"),
        content: String::from("Rust သင်ယူခြင်း ပျော်စရာကောင်းပါတယ်!"),
    };

    println!("Tweet: {}", tweet.summarize());
    println!("Preview: {}", tweet.preview());
}
```

## Trait Bound များ

function မှာ trait bound သုံးပုံ:

```rust
// ဒီ function က Summary trait implement လုပ်ထားတဲ့ item တွေကိုပဲ လက်ခံပါတယ်
fn notify(item: &impl Summary) {
    println!("သတင်း! {}", item.summarize());
}

// ဒါက အပေါ်ကနဲ့ တူတူပဲ ဒါပေမယ့် trait bound syntax သုံးထားပါတယ်
fn notify2<T: Summary>(item: &T) {
    println!("သတင်း! {}", item.summarize());
}

// multiple traits
fn display_and_summarize(item: &(impl Summary + std::fmt::Display)) {
    println!("{}", item);
    println!("{}", item.summarize());
}

// where clause သုံးခြင်း (ပိုဖတ်ရလွယ်ပါတယ်)
fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: std::fmt::Display + Clone,
    U: Clone + Summary,
{
    println!("{}", t);
    u.summarize().len() as i32
}
```

## Trait ဖြင့် Return Type

```rust
fn create_summarizable() -> impl Summary {
    Tweet {
        username: String::from("bot"),
        content: String::from("automated message"),
    }
}
```

## လေ့ကျင့်ခန်း

1. `Printable` trait ကို `print()` method ဖြင့် သတ်မှတ်ပြီး `Book` struct မှာ implement လုပ်ပါ
2. `Describable` trait ကို default method ပါအောင် ရေးပါ
3. generic function တစ်ခုရေးပြီး multiple trait bounds သုံးပါ
