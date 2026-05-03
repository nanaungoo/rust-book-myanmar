// ============================================================
// အခန်း ၈ - HashMaps (hash map များ)
// HashMap, insert, get, entry API, iteration
// ============================================================

use std::collections::HashMap;

fn main() {
    // ---- HashMap ဖန်တီးခြင်း ----
    println!("--- Creating HashMap ---");
    let mut scores: HashMap<String, i32> = HashMap::new();

    // insert
    scores.insert(String::from("မောင်"), 95);
    scores.insert(String::from("မြ"), 88);
    scores.insert(String::from("ကိုကို"), 72);
    println!("scores: {:?}", scores);

    // ---- get (ဖတ်ခြင်း) ----
    println!("\n--- Get ---");
    let name = String::from("မောင်");
    match scores.get(&name) {
        Some(score) => println!("{}: {} မှတ်", name, score),
        None => println!("{}: မတွေ့ပါ", name),
    }

    // get ရဲ့ copied/cloned
    let score = scores.get("မြ").copied().unwrap_or(0);
    println!("မြ: {} မှတ်", score);

    // ---- iteration ----
    println!("\n--- Iteration ---");
    for (key, value) in &scores {
        println!("  {}: {} မှတ်", key, value);
    }

    // ---- entry API (ထည့်/ပြောင်း) ----
    println!("\n--- Entry API ---");
    // entry + or_insert: မရှိရင်ထည့်, ရှိရင်ဘာမှမလုပ်
    scores.entry(String::from("အောင်")).or_insert(80);
    println!("after or_insert: {:?}", scores);

    // entry + or_insert_with: closure ဖြင့် default value
    scores.entry(String::from("စိုး")).or_insert_with(|| 65);
    println!("after or_insert_with: {:?}", scores);

    // entry ဖြင့် update (word count pattern)
    println!("\n--- Word Count (Entry Pattern) ---");
    let text = "hello world hello rust hello world rust";
    let mut word_count: HashMap<&str, i32> = HashMap::new();

    for word in text.split_whitespace() {
        // entry ရှိရင် value ယူပြီး +1, မရှိရင် 0 ထည့်ပြီး +1
        let count = word_count.entry(word).or_insert(0);
        *count += 1; // dereference ဖြင့်တိုး
    }
    println!("word counts: {:?}", word_count);

    // ---- contains_key ----
    println!("\n--- Contains Key ---");
    println!("မောင် ရှိလား? {}", scores.contains_key("မောင်"));
    println!("ဇော် ရှိလား? {}", scores.contains_key("ဇော်"));

    // ---- remove ----
    println!("\n--- Remove ---");
    scores.remove("အောင်");
    println!("after remove: {:?}", scores);

    // ---- from tuples ----
    println!("\n--- From Tuples ---");
    let teams = vec![
        (String::from("Blue"), 10),
        (String::from("Red"), 50),
        (String::from("Green"), 30),
    ];
    let team_scores: HashMap<String, i32> = teams.into_iter().collect();
    println!("teams: {:?}", team_scores);

    // ---- overwrite ----
    println!("\n--- Overwrite ---");
    let mut map = HashMap::new();
    map.insert("key", "old_value");
    println!("old: {:?}", map);
    map.insert("key", "new_value"); // ထပ်ထည့်ရင် overwrite
    println!("new: {:?}", map);

    // ---- value type ကွဲ ----
    println!("\n--- Mixed Value Types (with Enum) ---");
    #[derive(Debug)]
    enum ConfigValue {
        Int(i32),
        Bool(bool),
        Str(String),
    }

    let mut config: HashMap<&str, ConfigValue> = HashMap::new();
    config.insert("port", ConfigValue::Int(8080));
    config.insert("debug", ConfigValue::Bool(true));
    config.insert("name", ConfigValue::Str(String::from("MyApp")));

    for (key, value) in &config {
        println!("  {} = {:?}", key, value);
    }

    // ---- multi-value map ----
    println!("\n--- Vec as Value ---");
    let mut groups: HashMap<&str, Vec<&str>> = HashMap::new();
    groups.entry("fruit").or_insert_with(Vec::new).push("apple");
    groups.entry("fruit").or_insert_with(Vec::new).push("banana");
    groups.entry("veggie").or_insert_with(Vec::new).push("carrot");

    for (group, items) in &groups {
        println!("  {}: {:?}", group, items);
    }
}
