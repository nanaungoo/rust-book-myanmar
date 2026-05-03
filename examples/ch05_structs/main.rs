// ============================================================
// အခန်း ၅ - Structs (ဖွဲ့စည်းပုံများ)
// struct သတ်မှတ်ခြင်း, field init shorthand, tuple structs
// ============================================================

// ---- struct သတ်မှတ်ခြင်း ----
struct User {
    username: String,
    email: String,
    age: u32,
    active: bool,
}

// ---- tuple struct ----
struct Color(i32, i32, i32);
struct Point(f64, f64, f64);

// ---- unit struct (field မပါ) ----
struct AlwaysEqual;

fn main() {
    // ---- struct instance ဖန်တီးခြင်း ----
    println!("--- Struct Instance ---");
    let user1 = User {
        username: String::from("မောင်"),
        email: String::from("maung@example.com"),
        age: 25,
        active: true,
    };
    println!("user: {}, email: {}, age: {}",
        user1.username, user1.email, user1.age);

    // ---- mutable struct ----
    println!("\n--- Mutable Struct ---");
    let mut user2 = User {
        username: String::from("မြ"),
        email: String::from("mya@example.com"),
        age: 30,
        active: true,
    };
    user2.email = String::from("mya_new@example.com"); // field ပြောင်း
    println!("updated email: {}", user2.email);

    // ---- field init shorthand ----
    println!("\n--- Field Init Shorthand ---");
    let username = String::from("ကိုကို");
    let email = String::from("koko@example.com");
    // variable name နဲ့ field name တူရင် shorthand သုံးရ
    let user3 = User {
        username,    // username: username နဲ့တူ
        email,       // email: email နဲ့တူ
        age: 28,
        active: true,
    };
    println!("shorthand user: {}", user3.username);

    // ---- struct update syntax (..) ----
    println!("\n--- Struct Update ---");
    let user4 = User {
        email: String::from("new@example.com"),
        username: String::from("အသစ်"),
        ..user3 // ကျန်တဲ့ field တွေ user3 ကယူ
    };
    println!("user4: {}, age: {}", user4.username, user4.age);

    // ---- tuple struct ----
    println!("\n--- Tuple Structs ---");
    let black = Color(0, 0, 0);
    let origin = Point(0.0, 0.0, 0.0);
    println!("black = ({}, {}, {})", black.0, black.1, black.2);
    println!("origin = ({}, {}, {})", origin.0, origin.1, origin.2);

    // destructuring
    let Color(r, g, b) = black;
    println!("r={}, g={}, b={}", r, g, b);

    // ---- unit struct ----
    println!("\n--- Unit Struct ---");
    let _eq = AlwaysEqual; // field မပါ

    // ---- struct ကို function parameter အဖြစ် ----
    println!("\n--- Struct in Functions ---");
    print_user(&user1);
    println!("area = {}", rectangle_area(10.5, 5.2));

    // ---- struct ကို return လုပ်ခြင်း ----
    let admin = create_admin("admin");
    println!("admin: {}, active: {}", admin.username, admin.active);

    // ---- Debug trait ဖြင့် print ----
    println!("\n--- Debug Print ---");
    println!("user1 = {:?}", user1);

    // ---- အသုံးဝင်တဲ့ struct ဥပမာ ----
    println!("\n--- Rectangle Example ---");
    let rect = Rectangle {
        width: 30.0,
        height: 50.0,
    };
    println!("ဧရိယာ = {}", rect.width * rect.height);
    println!("ပတ်လည် = {}", 2.0 * (rect.width + rect.height));
}

// struct reference parameter
fn print_user(user: &User) {
    println!("👤 {} ({})", user.username, user.age);
}

// struct return
fn create_admin(name: &str) -> User {
    User {
        username: String::from(name),
        email: String::from("admin@example.com"),
        age: 0,
        active: true,
    }
}

struct Rectangle {
    width: f64,
    height: f64,
}

fn rectangle_area(w: f64, h: f64) -> f64 {
    w * h
}
