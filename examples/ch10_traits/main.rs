// ============================================================
// အခန်း ၁၀ - Traits (ဂုဏ်သတ္တိများ)
// trait definition, default methods, impl Trait, trait bounds
// ============================================================
// Trait သည် behavior ကိုဖော်ပြသော interface ဖြစ်
// Java interface / Go interface / Haskell typeclass နဲ့ဆင်

// ---- Trait သတ်မှတ်ခြင်း ----
trait Summary {
    // required method (implement လုပ်ရ)
    fn summarize(&self) -> String;

    // default method (override လုပ်နိုင်/မလုပ်နိုင်)
    fn preview(&self) -> String {
        format!("{}...", &self.summarize()[..20.min(self.summarize().len())])
    }
}

// ---- Struct များ ----
struct NewsArticle {
    title: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
}

struct BlogPost {
    title: String,
    body: String,
}

// ---- Trait implement ----
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, ရေးသားသူ: {}", self.title, self.author)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }

    // default method ကို override
    fn preview(&self) -> String {
        format!("🐦 @{} says...", self.username)
    }
}

impl Summary for BlogPost {
    fn summarize(&self) -> String {
        format!("📝 {}", self.title)
    }
}

// ---- Trait as Parameter (impl Trait) ----
fn notify(item: &impl Summary) {
    println!("📢 Breaking: {}", item.summarize());
}

// ---- Trait Bound Syntax ----
fn notify_verbose<T: Summary>(item: &T) {
    println!("📢 {}", item.summarize());
    println!("   Preview: {}", item.preview());
}

// ---- Multiple trait bounds ----
fn print_and_display<T: Summary + std::fmt::Debug>(item: &T) {
    println!("{:?} → {}", item, item.summarize());
}

// ---- where clause ----
fn complex_function<T, U>(t: &T, u: &U) -> String
where
    T: Summary,
    U: Summary + std::fmt::Display,
{
    format!("{} and {}", t.summarize(), u)
}

// ---- Return trait ----
fn create_summary() -> Box<dyn Summary> {
    Box::new(Tweet {
        username: String::from("rustacean"),
        content: String::from("Rust is awesome!"),
    })
}

// ---- Trait ဖြင့် utility ----
trait Printable {
    fn print(&self);
}

impl Printable for i32 {
    fn print(&self) {
        println!("  number: {}", self);
    }
}

impl Printable for String {
    fn print(&self) {
        println!("  string: {}", self);
    }
}

fn print_item(item: &impl Printable) {
    item.print();
}

// ---- Default trait implementation ----
trait Describable {
    fn name(&self) -> &str;

    // default implementation
    fn describe(&self) -> String {
        format!("I am {}", self.name())
    }
}

struct Dog {
    name: String,
}

impl Describable for Dog {
    fn name(&self) -> &str {
        &self.name
    }
    // describe() ကို override မလုပ် → default သုံး
}

fn main() {
    // ---- Trait objects ----
    println!("--- Trait Methods ---");
    let article = NewsArticle {
        title: String::from("Rust 1.70 ထွက်ပြီ"),
        author: String::from("Rust Team"),
        content: String::from("New features..."),
    };

    let tweet = Tweet {
        username: String::from("rustlang"),
        content: String::from("Hello Rustaceans!"),
    };

    println!("article: {}", article.summarize());
    println!("tweet: {}", tweet.summarize());

    // ---- impl Trait parameter ----
    println!("\n--- impl Trait ---");
    notify(&article);
    notify(&tweet);
    notify_verbose(&tweet);

    // ---- Default method ----
    println!("\n--- Default Methods ---");
    println!("article preview: {}", article.preview());
    println!("tweet preview: {}", tweet.preview());

    // ---- Dynamic dispatch ----
    println!("\n--- Dynamic Dispatch ---");
    let items: Vec<Box<dyn Summary>> = vec![
        Box::new(article),
        Box::new(tweet),
        Box::new(BlogPost {
            title: String::from("Rust Guide"),
            body: String::from("Learn Rust step by step..."),
        }),
    ];

    for item in &items {
        println!("• {}", item.summarize());
    }

    // ---- Return trait ----
    println!("\n--- Return Trait ---");
    let summary = create_summary();
    println!("created: {}", summary.summarize());

    // ---- Printable trait ----
    println!("\n--- Printable Trait ---");
    print_item(&42);
    let s = String::from("Hello");
    print_item(&s);

    // ---- Describable ----
    println!("\n--- Describable Trait ---");
    let dog = Dog { name: String::from("Buddy") };
    println!("{}", dog.describe());
}
