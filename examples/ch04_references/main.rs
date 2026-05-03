// ============================================================
// အခန်း ၄ - References (ကိုးကားချက်များ)
// & (immutable ref), &mut (mutable ref), borrowing rules
// ============================================================
// Reference ဖြင့် ownership မယူဘဲ data ကို access လုပ်နိုင်
// "borrowing" လို့ခေါ်ပါတယ်

fn main() {
    // ---- Immutable reference (&T) ----
    println!("--- Immutable Reference ---");
    let s1 = String::from("မင်္ဂလာပါ");
    let len = calculate_length(&s1); // &s1 = reference ပေး (borrow)
    println!("'{}' ၏ အရှည် = {}", s1, len);
    // s1 ကို ဆက်သုံးနိုင် - ownership မပေးခဲ့

    // ---- Multiple immutable references ----
    println!("\n--- Multiple immutable refs ---");
    let s = String::from("Rust");
    let r1 = &s; // ✅ immutable ref အများကြီးရ
    let r2 = &s; // ✅ ခွင့်ပြုထား
    let r3 = &s; // ✅
    println!("r1={}, r2={}, r3={}", r1, r2, r3);

    // ---- Mutable reference (&mut T) ----
    println!("\n--- Mutable Reference ---");
    let mut s = String::from("Hello");
    println!("ပြောင်းမတိုင်ခင်: {}", s);
    change(&mut s); // &mut = mutable reference
    println!("ပြောင်းပြီး: {}", s);

    // ---- Borrowing rules ----
    println!("\n--- Borrowing Rules ---");

    // Rule 1: တပြိုင်နက် immutable ref အများကြီးရနိုင်
    let mut data = String::from("rule1");
    let r1 = &data;
    let r2 = &data;
    println!("immutable refs: {}, {}", r1, r2);
    // r1, r2 ကိုနောက်ဆုံးသုံးတဲ့နေရာပြီးရင် scope ကျော်

    // Rule 2: mutable ref တစ်ခုတည်းသာရ
    let r3 = &mut data; // ✅ immutable ref တွေ scope ကျော်ပြီ
    r3.push_str(" modified");
    println!("mutable ref result: {}", r3);

    // ❌ ဒီလိုမရ:
    // let r4 = &data;
    // let r5 = &mut data;  // immutable + mutable တပြိုင်နက်မရ

    // ---- Reference ကို function ဆီပေးခြင်း ----
    println!("\n--- Ref with functions ---");
    let mut name = String::from("မောင်");
    add_title(&mut name);
    println!("{}: {}", name, name.len());

    // ---- Dangling reference မဖြစ်အောင် ----
    println!("\n--- No dangling ref ---");
    let reference_to_nothing = no_dangle();
    println!("safe ref: {}", reference_to_nothing);

    // ---- Struct နဲ့ reference ----
    println!("\n--- Struct references ---");
    let mut book = Book {
        title: String::from("Rust Book"),
        pages: 300,
    };
    print_book(&book);       // immutable borrow
    book.pages = 350;        // mutable access
    update_pages(&mut book); // mutable borrow
    println!("updated pages: {}", book.pages);
}

// &String parameter = immutable reference (ဖတ်ရုံ)
fn calculate_length(s: &String) -> usize {
    s.len()
    // s ကို drop မလုပ် - owner မဟုတ်လို့
}

// &mut String = mutable reference (ပြောင်းလဲနိုင်)
fn change(s: &mut String) {
    s.push_str(", World!");
}

fn add_title(name: &mut String) {
    name.insert_str(0, "ကို "); // ရှေ့မှာ ကို ထည့်
}

// dangling reference မဖြစ်အောင် - value ကိုယ်တိုင်ပြန်
fn no_dangle() -> String {
    let s = String::from("safe");
    s // ownership move ဖြစ်ပြီး reference ကျန်မနေ
}

struct Book {
    title: String,
    pages: u32,
}

fn print_book(book: &Book) {
    println!("📚 {} - {} pages", book.title, book.pages);
}

fn update_pages(book: &mut Book) {
    book.pages += 50;
}
