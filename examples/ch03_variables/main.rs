// ============================================================
// အခန်း ၃ - Variables (ကိန်းရှင်များ)
// let, mut, shadowing, const အသုံးပြုနည်း
// ============================================================
// Rust မှာ variable များ default immutable ဖြစ်ပါတယ်

fn main() {
    // ---- let - immutable variable ----
    let x = 5; // immutable variable
    println!("x = {}", x);
    // x = 6; // ❌ compile error! immutable ကိုပြောင်းလို့မရ

    // ---- let mut - mutable variable ----
    let mut y = 10; // mutable variable
    println!("y (ပထမ) = {}", y);
    y = 20; // ✅ mut ကြောင့် ပြောင်းလို့ရ
    println!("y (ဒုတိယ) = {}", y);

    // ---- Shadowing - တူညီတဲ့နာမည်ဖြင့် ပြန်သတ်မှတ်ခြင်း ----
    let z = 5;
    println!("z (ပထမ) = {}", z);

    // let ထပ်သုံးပြီး shadowing လုပ်နိုင်
    let z = z + 1; // ယခင် z ကို shadow လုပ်
    println!("z (shadow +1) = {}", z);

    // shadowing ဖြင့် type ပါပြောင်းနိုင်
    let z = "ယခု z သည် string ဖြစ်သည်"; // type ပြောင်းသွား
    println!("z (string shadow) = {}", z);

    // ---- const - compile-time constant ----
    // SCREAMING_SNAKE_CASE naming convention သုံးရ
    const MAX_POINTS: u32 = 100_000; // underscore ဖြင့်ဖတ်ရလွယ်အောင်
    const PI: f64 = 3.14159265;
    const APP_NAME: &str = "Rust Myanmar";
    println!("MAX_POINTS = {}", MAX_POINTS);
    println!("PI = {}", PI);
    println!("APP_NAME = {}", APP_NAME);

    // ---- Type annotation ----
    let age: i32 = 25;           // explicit type
    let name: &str = "Rust";     // string slice type
    let is_fun: bool = true;     // boolean type
    println!("age = {}, name = {}, is_fun = {}", age, name, is_fun);

    // ---- Multiple let bindings ----
    let (a, b) = (10, 20); // destructuring
    println!("a = {}, b = {}", a, b);

    // ---- Unused variable warning ရှောင်ရန် ----
    let _unused = 42; // _ prefix ဖြင့် warning မပေးအောင်
    println!("variables အားလုံး သင်ယူပြီးပါပြီ!");
}
