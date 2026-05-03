// ============================================================
// အခန်း ၄ - Slices (အပိုင်းအစများ)
// string slices &str, array slices &[T]
// ============================================================
// Slice သည် data ၏ တစ်စိတ်တစ်ပိုင်းကို reference လုပ်ခြင်းဖြစ်

fn main() {
    // ---- String Slice (&str) ----
    println!("--- String Slices ---");
    let s = String::from("မင်္ဂလာပါကမ္ဘာ");

    // byte index ဖြင့် slice ယူ (မြန်မာစာ multi-byte)
    let hello = &s[0..15];  // "မင်္ဂလာပါ" (UTF-8 bytes)
    let world = &s[15..];   // "ကမ္ဘာ" (ကျန်တာအကုန်)
    println!("hello slice: {}", hello);
    println!("world slice: {}", world);

    // English string ဖြင့် slice
    let text = String::from("Hello World");
    let hw = &text[0..5]; // "Hello"
    println!("text slice: {}", hw);

    // shorthand syntax
    let s2 = &text[..5];  // 0 မှ
    let s3 = &text[6..];  // နောက်ဆုံးအထိ
    let s4 = &text[..];   // အကုန်
    println!("{} {} {}", s2, s3, s4);

    // string literal ကိုယ်တိုင်က slice ဖြစ်
    let literal: &str = "I am a slice"; // &str type
    println!("literal: {}", literal);

    // ---- function parameter အဖြစ် &str ----
    println!("\n--- &str parameters ---");
    let word = String::from("Rust Programming");
    let first = first_word(&word);
    println!("ပထမဆုံးစကားလုံး: {}", first);

    // literal ဖြင့်လည်းခေါ်နိုင်
    println!("literal first word: {}", first_word("Hello Myanmar"));

    // ---- Array Slices (&[T]) ----
    println!("\n--- Array Slices ---");
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let middle = &numbers[3..7]; // [4, 5, 6, 7]
    println!("middle slice: {:?}", middle);

    let first_three = &numbers[..3]; // [1, 2, 3]
    println!("first three: {:?}", first_three);

    let last_two = &numbers[8..]; // [9, 10]
    println!("last two: {:?}", last_two);

    // ---- slice parameter ----
    println!("\n--- slice functions ---");
    let arr = [10, 20, 30, 40, 50];
    println!("sum = {}", sum_slice(&arr));
    println!("first half sum = {}", sum_slice(&arr[..3]));

    // ---- slice ဖြင့် find ----
    let data = [3, 7, 1, 9, 4, 6, 2, 8, 5];
    println!("\n{:?}", data);
    println!("max = {}", find_max(&data));
    println!("min = {}", find_min(&data[2..6])); // [1,9,4,6] ထဲက min

    // ---- mutable slice ----
    println!("\n--- Mutable Slice ---");
    let mut scores = [80, 90, 70, 85, 95];
    println!("မတိုင်ခင်: {:?}", scores);
    double_values(&mut scores[..3]); // ပထမ ၃ ခုကို ၂ ဆတိုး
    println!("ပြောင်းပြီး: {:?}", scores);
}

// &str = string slice (String ရော literal ရောလက်ခံ)
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s // space မရှိရင် တစ်ခုလုံးပြန်
}

// &[i32] = array slice
fn sum_slice(arr: &[i32]) -> i32 {
    let mut total = 0;
    for &val in arr {
        total += val;
    }
    total
}

fn find_max(arr: &[i32]) -> i32 {
    let mut max = arr[0];
    for &val in &arr[1..] {
        if val > max {
            max = val;
        }
    }
    max
}

fn find_min(arr: &[i32]) -> i32 {
    let mut min = arr[0];
    for &val in &arr[1..] {
        if val < min {
            min = val;
        }
    }
    min
}

// &mut [i32] = mutable slice
fn double_values(arr: &mut [i32]) {
    for val in arr.iter_mut() {
        *val *= 2;
    }
}
