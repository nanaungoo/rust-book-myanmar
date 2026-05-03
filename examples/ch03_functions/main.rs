// ============================================================
// အခန်း ၃ - Functions (function များ)
// fn, parameters, return values, statements vs expressions
// ============================================================
// Rust မှာ function များကို fn keyword ဖြင့်သတ်မှတ်ပါတယ်
// snake_case naming convention သုံးပါတယ်

fn main() {
    // function ခေါ်သုံးခြင်း
    greet();

    // parameter ပါတဲ့ function
    let name = "မြန်မာ";
    greet_name(name);

    // multiple parameters
    add(10, 20);

    // return value ပါတဲ့ function
    let result = multiply(6, 7);
    println!("6 × 7 = {}", result);

    // expression-based return
    let sum = add_and_double(3, 4);
    println!("(3 + 4) × 2 = {}", sum);

    // statement vs expression ကွာခြားချက်
    demonstrate_statement_vs_expression();

    // early return
    let val = check_positive(5);
    println!("check_positive(5) = {}", val);
    let val2 = check_positive(-3);
    println!("check_positive(-3) = {}", val2);

    // higher-order function
    let numbers = [1, 2, 3, 4, 5];
    let total = sum_array(&numbers);
    println!("{:?} ရဲ့ စုစုပေါင်း = {}", numbers, total);
}

// ---- function ရိုးရိုး (no parameters, no return) ----
fn greet() {
    println!("မင်္ဂလာပါ! Rust ကမ္ဘာမှ ကြိုဆိုပါတယ်");
}

// ---- parameter ပါတဲ့ function ----
fn greet_name(name: &str) {
    println!("မင်္ဂလာပါ {}!", name);
}

// ---- ကိန်း ၂ ခု ပေါင်းခြင်း ----
fn add(a: i32, b: i32) {
    println!("{} + {} = {}", a, b, a + b);
}

// ---- return value ပါတဲ့ function (-> type) ----
fn multiply(a: i32, b: i32) -> i32 {
    a * b  // semicolon မပါ → expression, return value ဖြစ်
}

// ---- expression return (နောက်ဆုံး expression ကို return) ----
fn add_and_double(a: i32, b: i32) -> i32 {
    let sum = a + b;
    sum * 2 // semicolon မပါ → return value
}

// ---- statement vs expression ----
fn demonstrate_statement_vs_expression() {
    // Statement - action လုပ်ပြီး value မပြန်
    let _x = 5; // ဒါက statement

    // Expression - value တစ်ခုပြန်ပေး
    let y = {
        let a = 3;
        let b = 4;
        a + b  // semicolon မပါ → expression, value ပြန်
    };
    println!("expression block result: {}", y);

    // semicolon ထည့်ရင် statement ဖြစ်သွား
    let z = {
        let a = 10;
        let b = 20;
        a + b; // semicolon → () unit type ပြန်
    };
    println!("statement block result (unit): {:?}", z);
}

// ---- early return (အစောပြန်ခြင်း) ----
fn check_positive(n: i32) -> bool {
    if n < 0 {
        return false; // အစောပြန်
    }
    true // နောက်ဆုံး expression
}

// ---- array reference parameter ----
fn sum_array(arr: &[i32]) -> i32 {
    let mut total = 0;
    for &num in arr {
        total += num;
    }
    total
}
