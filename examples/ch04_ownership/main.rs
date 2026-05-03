// ============================================================
// အခန်း ၄ - Ownership (ပိုင်ဆိုင်မှု)
// Rust ၏ အဓိက feature - ownership rules
// ============================================================
// Rust မှာ ownership rules ၃ ခုရှိပါတယ်:
// 1. တန်ဖိုးတိုင်းမှာ owner တစ်ခုတည်းရှိ
// 2. owner တစ်ခုတည်းသာ တပြိုင်နက်ရှိနိုင်
// 3. owner scope ကကျော်သွားရင် value က drop ဖြစ်

fn main() {
    // ---- Ownership basics ----
    {
        let s1 = String::from("မင်္ဂလာပါ"); // s1 သည် owner ဖြစ်
        println!("s1 = {}", s1);
    } // s1 scope ကျော် → drop ဖြစ်

    // ---- Move semantics ----
    println!("\n--- Move ---");
    let s1 = String::from("မြန်မာ");
    let s2 = s1; // s1 ရဲ့ ownership ကို s2 ဆီ move
    // println!("{}", s1); // ❌ compile error! s1 ကို move လုပ်ပြီး
    println!("s2 = {}", s2); // ✅ s2 က owner ဖြစ်သွား

    // ---- Clone (Heap data ကူးယူခြင်း) ----
    println!("\n--- Clone ---");
    let s3 = String::from("Hello");
    let s4 = s3.clone(); // deep copy - heap data ကူးယူ
    println!("s3 = {}, s4 = {}", s3, s4); // ✅ နှစ်ခုလုံးသုံးရ

    // ---- Copy types (Stack ပေါ်မှာရှိတဲ့ type) ----
    println!("\n--- Copy types ---");
    let a: i32 = 42;
    let b = a; // i32 သည် Copy trait ရှိ → move မဖြစ်
    println!("a = {}, b = {}", a, b); // ✅ နှစ်ခုလုံးသုံးရ

    let x = true;
    let y = x; // bool လည်း Copy
    println!("x = {}, y = {}", x, y);

    // Copy types: i32, f64, bool, char, tuple of Copy types
    let t1 = (1, 2.0, true);
    let t2 = t1; // tuple of Copy types → Copy
    println!("t1 = {:?}, t2 = {:?}", t1, t2);

    // ---- Function နဲ့ ownership ----
    println!("\n--- Function ownership ---");
    let name = String::from("Rust");
    take_ownership(name); // ownership move ဖြစ်
    // println!("{}", name); // ❌ name ကို function ဆီ move လုပ်ပြီး

    let num = 100;
    make_copy(num); // Copy type → ကူးယူ
    println!("num ကို ဆက်သုံးရ: {}", num); // ✅ သုံးရ

    // ---- Return value ဖြင့် ownership ပြန်ပေးခြင်း ----
    println!("\n--- Return ownership ---");
    let s = give_ownership();
    println!("ပြန်ရတဲ့ value: {}", s);

    let s2 = String::from("ကမ္ဘာ");
    let s3 = take_and_give_back(s2);
    println!("ပြန်ရတဲ့ value: {}", s3);

    // ---- Stack vs Heap ----
    println!("\n--- Stack vs Heap ---");
    println!("Stack: i32, f64, bool, char (fixed size, fast)");
    println!("Heap: String, Vec<T>, Box<T> (dynamic size)");
    let stack_val = 42;               // Stack ပေါ်မှာ
    let heap_val = String::from("Hi"); // Heap ပေါ်မှာ
    println!("Stack value: {}", stack_val);
    println!("Heap value: {}", heap_val);
}

fn take_ownership(s: String) {
    println!("ownership ရယူ: {}", s);
} // s က drop ဖြစ်

fn make_copy(n: i32) {
    println!("copy ရယူ: {}", n);
} // n က drop ဖြစ်ပေမယ့် Copy type ဖြစ်လို့ original ထိခိုက်မှုမရှိ

fn give_ownership() -> String {
    String::from("ပိုင်ဆိုင်မှုပေး")
}

fn take_and_give_back(s: String) -> String {
    s // ownership ပြန်ပေး
}
