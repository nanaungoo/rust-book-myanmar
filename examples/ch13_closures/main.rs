// ============================================================
// အခန်း ၁၃ - Closures (closure များ)
// closures, Fn/FnMut/FnOnce, move, capturing variables
// ============================================================
// Closure သည် anonymous function ဖြစ်ပြီး
// environment က variable များကို capture လုပ်နိုင်

fn main() {
    // ---- Basic Closure ----
    println!("--- Basic Closure ---");
    // |parameter| expression
    let add = |a, b| a + b;
    println!("add(3, 4) = {}", add(3, 4));

    // type annotation ပါနိုင်
    let multiply = |a: i32, b: i32| -> i32 { a * b };
    println!("multiply(5, 6) = {}", multiply(5, 6));

    // single expression (braces မလို)
    let greet = |name| println!("မင်္ဂလာပါ {}!", name);
    greet("Rust");

    // multi-line closure
    let calculate = |x: i32| {
        let doubled = x * 2;
        let result = doubled + 10;
        result
    };
    println!("calculate(5) = {}", calculate(5));

    // ---- Capturing Variables ----
    println!("\n--- Capturing Variables ---");
    let name = String::from("မြန်မာ");
    // closure က name ကို capture (borrow)
    let greeting = || println!("Hello {}", name);
    greeting();
    println!("name still accessible: {}", name); // ✅

    // mutable capture
    let mut count = 0;
    let mut increment = || {
        count += 1;
        println!("count = {}", count);
    };
    increment();
    increment();
    increment();
    println!("final count = {}", count);

    // ---- Fn Trait များ ----
    println!("\n--- Fn Traits ---");
    // Fn     - immutable borrow (ဖတ်ရုံ)
    // FnMut  - mutable borrow (ပြောင်းနိုင်)
    // FnOnce - ownership ယူ (တစ်ကြိမ်သာ)

    // Fn (immutable borrow)
    let text = String::from("Hello");
    let print_text = || println!("Fn: {}", text);
    print_text();
    print_text(); // အကြိမ်ကြိမ်ခေါ်နိုင်
    println!("text: {}", text); // ✅ still accessible

    // FnMut (mutable borrow)
    let mut items = vec![1, 2, 3];
    let mut add_item = |n| {
        items.push(n);
        println!("FnMut: {:?}", items);
    };
    add_item(4);
    add_item(5);
    println!("items: {:?}", items); // ✅

    // FnOnce (ownership taken)
    let data = String::from("consumed");
    let consume = move || {
        println!("FnOnce: {}", data);
        drop(data); // explicit drop
    };
    consume();
    // consume(); // ❌ ထပ်ခေါ်လို့မရ
    // println!("{}", data); // ❌ move ဖြစ်ပြီး

    // ---- move keyword ----
    println!("\n--- move keyword ---");
    let name = String::from("Rustacean");
    // move = closure ကို ownership ပေး
    let owned_closure = move || println!("I own: {}", name);
    owned_closure();
    // println!("{}", name); // ❌ move ဖြစ်ပြီး

    // ---- Closure as parameter ----
    println!("\n--- Closure as Parameter ---");
    fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
        f(x)
    }

    let double = |x| x * 2;
    let triple = |x| x * 3;
    println!("apply(double, 5) = {}", apply(double, 5));
    println!("apply(triple, 5) = {}", apply(triple, 5));

    // ---- Closure as return value ----
    println!("\n--- Closure as Return ---");
    fn make_adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
        Box::new(move |x| x + n)
    }

    let add5 = make_adder(5);
    let add10 = make_adder(10);
    println!("add5(3) = {}", add5(3));
    println!("add10(3) = {}", add10(3));

    // ---- Closure with higher-order functions ----
    println!("\n--- Higher-Order Functions ---");
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // filter + collect
    let evens: Vec<i32> = numbers.iter()
        .filter(|&&n| n % 2 == 0)
        .copied()
        .collect();
    println!("evens: {:?}", evens);

    // map + collect
    let doubled: Vec<i32> = numbers.iter()
        .map(|&n| n * 2)
        .collect();
    println!("doubled: {:?}", doubled);

    // fold (reduce)
    let sum = numbers.iter().fold(0, |acc, &x| acc + x);
    println!("sum: {}", sum);

    // ---- Closure comparison ----
    println!("\n--- Closure Summary ---");
    println!("|| {{}}      → no parameters");
    println!("|x| x + 1  → single expression");
    println!("|a, b| {{}}  → multiple parameters");
    println!("move ||    → take ownership");
    println!("Fn         → immutable borrow (多次 call)");
    println!("FnMut      → mutable borrow (多次 call)");
    println!("FnOnce     → ownership (一次 call)");
}
