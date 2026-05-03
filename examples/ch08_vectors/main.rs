// ============================================================
// အခန်း ၈ - Vectors (vector များ)
// Vec<T>, push, pop, iteration, accessing elements
// ============================================================
// Vec<T> သည် dynamic array ဖြစ်ပြီး size ပြောင်းလဲနိုင်

fn main() {
    // ---- Vec ဖန်တီးခြင်း ----
    println!("--- Creating Vectors ---");
    let mut v1: Vec<i32> = Vec::new();         // empty vector
    let v2 = vec![1, 2, 3, 4, 5];              // macro ဖြင့်
    let v3 = vec![0; 10];                       // default value ဖြင့်

    println!("v1 (empty): {:?}", v1);
    println!("v2 (macro): {:?}", v2);
    println!("v3 (zeros): {:?}", v3);

    // ---- push (ထည့်ခြင်း) ----
    println!("\n--- Push ---");
    v1.push(10);
    v1.push(20);
    v1.push(30);
    v1.push(40);
    println!("push ပြီး: {:?}", v1);

    // ---- pop (ဖယ်ခြင်း) ----
    println!("\n--- Pop ---");
    let last = v1.pop(); // Option<T> ပြန်
    println!("pop: {:?}", last);
    println!("ကျန်တာ: {:?}", v1);

    // ---- Access (ဝင်ရောက်ကြည့်ခြင်း) ----
    println!("\n--- Access ---");
    let third = &v2[2];         // index ဖြင့် (panic if out of bounds)
    println!("v2[2] = {}", third);

    // safe access
    match v2.get(10) {
        Some(val) => println!("v2[10] = {}", val),
        None => println!("v2[10] = index out of bounds!"),
    }

    // ---- len, is_empty ----
    println!("\n--- Size ---");
    println!("v2 length = {}", v2.len());
    println!("v2 is_empty = {}", v2.is_empty());
    println!("v1 length = {}", v1.len());

    // ---- iteration ----
    println!("\n--- Iteration ---");
    // immutable iteration
    print!("values: ");
    for val in &v2 {
        print!("{} ", val);
    }
    println!();

    // mutable iteration
    let mut numbers = vec![1, 2, 3, 4, 5];
    println!("before: {:?}", numbers);
    for val in &mut numbers {
        *val *= 10; // dereference ဖြင့်ပြောင်း
    }
    println!("after ×10: {:?}", numbers);

    // enumerate
    println!("\nenumerate:");
    for (i, val) in v2.iter().enumerate() {
        println!("  [{}] = {}", i, val);
    }

    // ---- insert, remove ----
    println!("\n--- Insert & Remove ---");
    let mut data = vec![10, 20, 30, 40, 50];
    println!("original: {:?}", data);

    data.insert(2, 25); // index 2 မှာထည့်
    println!("insert(2,25): {:?}", data);

    data.remove(0); // index 0 ကဖယ်
    println!("remove(0): {:?}", data);

    // ---- contains, sort ----
    println!("\n--- Contains & Sort ---");
    let mut scores = vec![85, 92, 78, 95, 88, 76, 91];
    println!("scores: {:?}", scores);
    println!("contains 95: {}", scores.contains(&95));
    println!("contains 100: {}", scores.contains(&100));

    scores.sort();
    println!("sorted: {:?}", scores);

    // ---- retain (filter in-place) ----
    println!("\n--- Retain ---");
    let mut nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    nums.retain(|&x| x % 2 == 0); // စုံကိန်းများသာထား
    println!("even only: {:?}", nums);

    // ---- dedup (duplicate ဖယ်) ----
    println!("\n--- Dedup ---");
    let mut duped = vec![1, 1, 2, 2, 3, 3, 3, 4];
    duped.dedup();
    println!("deduped: {:?}", duped);

    // ---- Vec ထဲမှာ enum ----
    println!("\n--- Vec with Enum ---");
    #[derive(Debug)]
    enum Cell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row: Vec<Cell> = vec![
        Cell::Int(42),
        Cell::Float(3.14),
        Cell::Text(String::from("Rust")),
    ];

    for cell in &row {
        match cell {
            Cell::Int(n) => println!("  int: {}", n),
            Cell::Float(f) => println!("  float: {:.2}", f),
            Cell::Text(s) => println!("  text: {}", s),
        }
    }

    // ---- capacity ----
    println!("\n--- Capacity ---");
    let mut v: Vec<i32> = Vec::with_capacity(100);
    println!("len={}, capacity={}", v.len(), v.capacity());
    v.push(1);
    println!("push 1 → len={}, capacity={}", v.len(), v.capacity());
}
