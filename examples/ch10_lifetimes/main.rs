// ============================================================
// အခန်း ၁၀ - Lifetimes (သက်တမ်းများ)
// lifetime annotations, 'a, struct with lifetimes, 'static
// ============================================================
// Lifetime သည် reference ဘယ်လောက်ကြာ valid ဖြစ်မလဲကိုဖော်ပြ
// Rust compiler က lifetime ကို အများအားဖြင့် ကိုယ်တိုင်ခန့်မှန်းပေး
// ဒါပေမယ့် ambiguous ဖြစ်တဲ့အခါ annotation လိုအပ်

// ---- Lifetime annotation ----
// 'a = lifetime parameter
// ဒါက "x ရော y ရော ရဲ့ lifetime ထဲက ပိုတိုတဲ့ဟာကို return lifetime အဖြစ်သုံး"
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// lifetime annotation မလိုတဲ့ case
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

// ---- Struct with lifetime ----
// reference ပါတဲ့ struct မှာ lifetime annotation လို
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,  // ဒီ reference သည် 'a lifetime ရှိ
}

impl<'a> Excerpt<'a> {
    fn new(text: &'a str, start: usize, end: usize) -> Excerpt<'a> {
        Excerpt {
            part: &text[start..end],
        }
    }

    fn level(&self) -> i32 {
        3 // reference မပါတဲ့ method → lifetime မလို
    }

    fn announce(&self, announcement: &str) -> &str {
        println!("Attention: {}", announcement);
        self.part // &'a str ပြန်
    }
}

// ---- 'static lifetime ----
// 'static = program တစ်ခုလုံးကြာ valid
fn static_str() -> &'static str {
    "I live forever!" // string literal = 'static
}

// ---- Multiple lifetime parameters ----
fn first_or_default<'a, 'b>(first: &'a str, default: &'b str) -> &'a str
where
    'b: 'a,  // 'b သည် 'a ထက်ပိုကြာ
{
    if first.is_empty() {
        // default ကို return လုပ်လို့မရ (lifetime မတူ)
        // ဒါကြောင့် 'b: 'a constraint လို
        default
    } else {
        first
    }
}

// ---- Lifetime elision rules ----
// Rule 1: တစ်ခုတည်းသော input lifetime ကို output က auto assign
// Rule 2: &self/&mut self ရှိရင် self ၏ lifetime ကို output က auto assign
// Rule 3: method မှာ &self ရှိရင် output lifetime = self lifetime
fn auto_lifetime(s: &str) -> &str { // lifetime မရေးလည်းရ
    s
}

// ---- Generic + Trait + Lifetime ----
use std::fmt::Display;

fn longest_with_announcement<'a, T: Display>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str {
    println!("Announcement: {}", ann);
    if x.len() > y.len() { x } else { y }
}

fn main() {
    // ---- basic lifetime ----
    println!("--- Basic Lifetime ---");
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("longest = '{}'", result);
    }
    // println!("{}", result); // ❌ string2 က drop ဖြစ်ပြီး

    // ---- lifetime with different scopes ----
    println!("\n--- Scope Demonstration ---");
    let s1 = String::from("hello");
    let s2 = String::from("hi");
    println!("longest: {}", longest(&s1, &s2));

    // ---- Struct with lifetime ----
    println!("\n--- Struct with Lifetime ---");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let excerpt = Excerpt::new(&novel, 0, 10);
    println!("excerpt: {:?}", excerpt);
    println!("level: {}", excerpt.level());

    let result = excerpt.announce("new excerpt");
    println!("announced: {}", result);

    // ---- first_word ----
    println!("\n--- first_word ---");
    let sentence = String::from("Hello World Rust");
    let word = first_word(&sentence);
    println!("first word: '{}'", word);

    // ---- 'static ----
    println!("\n--- 'static Lifetime ---");
    let s: &'static str = static_str();
    println!("static: {}", s);

    // string literal ကိုယ်တိုင်က 'static
    let literal: &'static str = "I'm static!";
    println!("literal: {}", literal);

    // ---- longest_with_announcement ----
    println!("\n--- Lifetime + Generic + Trait ---");
    let s1 = String::from("Rust is awesome");
    let s2 = String::from("Go");
    let result = longest_with_announcement(&s1, &s2, "Comparing languages");
    println!("winner: '{}'", result);

    // ---- Lifetime summary ----
    println!("\n--- Lifetime Summary ---");
    println!("'a       → named lifetime");
    println!("'_       → anonymous/elided lifetime");
    println!("'static  → entire program lifetime");
    println!("'b: 'a   → 'b outlives 'a");
}
