// ============================================================
// အခန်း ၈ - Strings (string များ)
// String vs &str, push_str, format!, UTF-8
// ============================================================
// Rust မှာ string ၂ မျိုးရှိ:
// String - heap-allocated, mutable, owned
// &str - string slice, immutable reference, borrowed

fn main() {
    // ---- String ဖန်တီးခြင်း ----
    println!("--- Creating Strings ---");
    let s1 = String::new();                    // empty
    let s2 = String::from("မင်္ဂလာပါ");         // from literal
    let s3 = "ကမ္ဘာ".to_string();                // to_string()
    let s4 = "Hello".to_owned();               // to_owned()

    println!("new: '{}'", s1);
    println!("from: '{}'", s2);
    println!("to_string: '{}'", s3);
    println!("to_owned: '{}'", s4);

    // ---- String vs &str ----
    println!("\n--- String vs &str ---");
    let owned: String = String::from("I own this");
    let borrowed: &str = "I'm a slice";

    println!("String: {}", owned);
    println!("&str: {}", borrowed);

    // &str → String
    let from_slice: String = borrowed.to_string();
    println!("&str → String: {}", from_slice);

    // String → &str (auto-deref)
    let slice: &str = &owned;
    println!("String → &str: {}", slice);

    // ---- push_str, push ----
    println!("\n--- Modify Strings ---");
    let mut greeting = String::from("Hello");
    greeting.push_str(", ");       // string slice ထည့်
    greeting.push('🦀');           // char တစ်ခုထည့်
    greeting.push_str("World!");
    println!("push result: {}", greeting);

    // ---- format! macro ----
    println!("\n--- format! Macro ---");
    let name = "မောင်";
    let age = 25;
    let info = format!("နာမည်: {}, အသက်: {}", name, age);
    println!("{}", info);

    // format ဖြင့် complex string
    let html = format!(
        "<div class=\"user\">{}</div>",
        format!("<h1>{}</h1><p>Age: {}</p>", name, age)
    );
    println!("HTML: {}", html);

    // ---- String operations ----
    println!("\n--- String Operations ---");
    let text = String::from("Hello, World!");
    println!("length (bytes): {}", text.len());     // byte count
    println!("is_empty: {}", text.is_empty());
    println!("contains 'World': {}", text.contains("World"));
    println!("starts_with 'Hello': {}", text.starts_with("Hello"));
    println!("replace: {}", text.replace("World", "Rust"));

    // ---- UTF-8 ----
    println!("\n--- UTF-8 ---");
    let myanmar = "မြန်မာ";
    println!("'{}' bytes = {}", myanmar, myanmar.len());       // bytes
    println!("'{}' chars = {}", myanmar, myanmar.chars().count()); // chars

    // char iteration
    print!("chars: ");
    for ch in myanmar.chars() {
        print!("{} ", ch);
    }
    println!();

    // byte iteration
    print!("bytes: ");
    for b in myanmar.bytes() {
        print!("{:02x} ", b);
    }
    println!();

    // ❌ index ဖြင့်ဝင်လို့မရ
    // let first = myanmar[0]; // compile error!
    // အစား chars().nth() သုံး
    println!("ပထမဆုံး char: {}", myanmar.chars().nth(0).unwrap());

    // ---- String concatenation ----
    println!("\n--- Concatenation ---");
    let mut s = String::from("Hello");
    let s2 = String::from(" World");

    // + operator (ownership ယူ)
    let s3 = s + &s2; // s ကို move, s2 ကို borrow
    println!("+: {}", s3);
    // println!("{}", s); // ❌ s က move ဖြစ်ပြီး

    // format! (ownership မယူ)
    let a = String::from("Rust");
    let b = String::from("Myanmar");
    let c = format!("{} + {}", a, b);
    println!("format: {}", c);
    println!("a still valid: {}", a); // ✅ a ကိုဆက်သုံးရ

    // ---- split, trim ----
    println!("\n--- Split & Trim ---");
    let csv = "apple,banana,cherry";
    let fruits: Vec<&str> = csv.split(',').collect();
    println!("split: {:?}", fruits);

    let padded = "  hello world  ";
    println!("trim: '{}'", padded.trim());
    println!("trim_start: '{}'", padded.trim_start());
    println!("trim_end: '{}'", padded.trim_end());

    // ---- lines ----
    println!("\n--- Lines ---");
    let multiline = "ပထမ\nဒုတိယ\nတတိယ";
    for (i, line) in multiline.lines().enumerate() {
        println!("  {}: {}", i + 1, line);
    }
}
