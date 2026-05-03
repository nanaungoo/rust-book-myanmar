// ============================================================
// အခန်း ၇ - Modules (module များ)
// mod, pub, use, super, self paths (inline modules)
// ============================================================
// Module ဖြင့် code ကို organize လုပ်နိုင်
// Visibility ကို pub keyword ဖြင့်ထိန်းချုပ်

// ---- inline module သတ်မှတ်ခြင်း ----
mod restaurant {
    // pub = public, ပြင်ပကနေ access လုပ်နိုင်
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("  waitlist ထဲထည့်ပါတယ်");
            seat_at_table();
        }

        fn seat_at_table() {
            println!("  စားပွဲမှာထိုင်ခိုင်းပါတယ်");
        }
    }

    pub mod serving {
        pub fn take_order() {
            println!("  order ယူပါတယ်");
            // super = parent module (restaurant)
            super::cook_order();
        }

        pub fn serve_order() {
            println!("  order ပို့ပါတယ်");
        }
    }

    // private function (pub မဟုတ်)
    fn cook_order() {
        println!("  ချက်ပြုတ်ပါတယ်");
    }

    // pub(crate) = crate အတွင်းမှာ public
    pub(crate) fn open_restaurant() {
        println!("🏪 စားသောက်ဆိုင်ဖွင့်ပါတယ်");
    }
}

// ---- use keyword ဖြင့် path တိုက်စေခြင်း ----
use restaurant::hosting;
use restaurant::serving::serve_order;

// ---- နောက်ထပ် module ----
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    // nested module
    pub mod advanced {
        pub fn power(base: i32, exp: u32) -> i32 {
            let mut result = 1;
            for _ in 0..exp {
                result *= base;
            }
            result
        }
    }
}

// ---- enum နဲ့ module ----
mod shapes {
    #[derive(Debug)]
    pub enum Shape {
        Circle(f64),
        Square(f64),
    }

    impl Shape {
        pub fn area(&self) -> f64 {
            match self {
                Shape::Circle(r) => std::f64::consts::PI * r * r,
                Shape::Shape(s) => s * s,
                _ => 0.0,
            }
        }
    }
}

// ---- re-export ----
mod utils {
    pub fn greet(name: &str) -> String {
        format!("မင်္ဂလာပါ {}!", name)
    }
}

fn main() {
    // ---- module function ခေါ်သုံး ----
    println!("--- Module Functions ---");
    hosting::add_to_waitlist();
    serving::take_order();
    serve_order();
    restaurant::open_restaurant();

    // ---- use ဖြင့် import ----
    println!("\n--- Math Module ---");
    println!("3 + 4 = {}", math::add(3, 4));
    println!("6 × 7 = {}", math::multiply(6, 7));
    println!("2^10 = {}", math::advanced::power(2, 10));

    // ---- self path ----
    println!("\n--- Self Path ---");
    // self:: သည် current module ကိုရည်ညွှန်း
    println!("greeting: {}", utils::greet("Rust"));

    // ---- as alias ----
    println!("\n--- Module Alias ---");
    use math::advanced as adv;
    println!("3^4 = {}", adv::power(3, 4));

    // ---- grouped use ----
    use math::{add, multiply};
    println!("add(5,6)={}, multiply(5,6)={}", add(5, 6), multiply(5, 6));

    // ---- visibility summary ----
    println!("\n--- Visibility Summary ---");
    println!("pub       → လုံးဝ public");
    println!("pub(crate) → crate အတွင်း public");
    println!("pub(super) → parent module အတွင်း public");
    println!("(none)    → private (current module သာ)");
}

// fix the Shape match arm
mod shapes_fix {
    pub use super::shapes::Shape as Shape2;
}
