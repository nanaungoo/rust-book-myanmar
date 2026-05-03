// ============================================================
// အခန်း ၃ - Data Types (ဒေတာအမျိုးအစားများ)
// i32, f64, bool, char, tuple, array
// ============================================================
// Rust သည် statically typed language ဖြစ်ပါတယ်
// compile time မှာ type အားလုံးကိုသိရပါမယ်

fn main() {
    // ---- ကိန်းပြည့် (Integer) အမျိုးအစားများ ----
    // i8, i16, i32(default), i64, i128 - အနုတ်ပါကိန်း
    // u8, u16, u32, u64, u128 - အနုတ်မပါကိန်း
    let a: i32 = 42;           // 32-bit integer
    let b: i64 = 1_000_000;    // underscore ဖြင့်ဖတ်လွယ်
    let c: u8 = 255;           // 0-255 range
    let d: isize = -100;       // pointer-sized integer
    println!("i32={}, i64={}, u8={}, isize={}", a, b, c, d);

    // ---- ကိန်းပြည့်မဟုတ် (Floating-point) ----
    let f1: f64 = 3.14159;     // 64-bit float (default)
    let f2: f32 = 2.718;       // 32-bit float
    println!("f64={}, f32={}", f1, f2);

    // ---- Boolean ----
    let is_rust_fun: bool = true;
    let is_hard: bool = false;
    println!("Rust ကပျော်စရာကောင်းလား? {}", is_rust_fun);
    println!("ခက်ခဲလား? {}", is_hard);
    println!("AND: {}, OR: {}", is_rust_fun && is_hard, is_rust_fun || is_hard);

    // ---- Character (4 bytes, Unicode) ----
    let letter: char = 'A';
    let emoji: char = '🦀';       // Unicode emoji
    let myanmar: char = 'မ';      // မြန်မာစာ
    println!("char: {}, emoji: {}, myanmar: {}", letter, emoji, myanmar);

    // ---- Tuple - အမျိုးအစားမတူတဲ့ value များစုစည်းခြင်း ----
    let person: (&str, i32, bool) = ("မောင်", 25, true);
    println!("tuple = {:?}", person);
    println!("နာမည်={}, အသက်={}, active={}", person.0, person.1, person.2);

    // destructuring
    let (name, age, active) = person;
    println!("destructured: {}, {}, {}", name, age, active);

    // ---- Array - တူညီတဲ့ type ၏ fixed-size collection ----
    let numbers: [i32; 5] = [10, 20, 30, 40, 50]; // type; size
    println!("array = {:?}", numbers);
    println!("ပထမ element = {}", numbers[0]);    // index 0
    println!("နောက်ဆုံး element = {}", numbers[4]); // index 4

    // default value ဖြင့် array ဖန်တီး
    let zeros = [0; 10]; // 0 ဖြင့် element ၁၀ ခု
    println!("zeros array = {:?}", zeros);

    // array length
    println!("numbers length = {}", numbers.len());

    // ---- 2D array ----
    let matrix: [[i32; 2]; 2] = [[1, 2], [3, 4]];
    println!("matrix = {:?}", matrix);
    println!("matrix[1][0] = {}", matrix[1][0]);
}
