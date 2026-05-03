// ============================================================
// အခန်း ၁ - Hello World
// ပထမဆုံး Rust program ရေးနည်း
// ============================================================
// println! သည် macro တစ်ခုဖြစ်ပြီး console မှာ text ထုတ်ပေးပါတယ်
// Rust မှာ main() function သည် program ၏ entry point ဖြစ်ပါတယ်

fn main() {
    // println! macro ဖြင့် string တစ်ခု print လုပ်ပါ
    println!("မင်္ဂလာပါ ကမ္ဘာ!");

    // format string ကိုလည်းသုံးနိုင်ပါတယ်
    println!("Rust မှ ကြိုဆိုပါတယ်!");

    // variable ထည့်ပြီး format လုပ်နည်း
    let language = "Rust";
    println!("ကျွန်တော် {} ကိုလေ့လာနေပါတယ်", language);

    // multiple arguments
    let year = 2024;
    println!("{} ခုနှစ်မှာ {} ကိုသင်ယူမယ်!", year, language);

    // debug format အသုံးပြုနည်း
    let numbers = [1, 2, 3, 4, 5];
    println!("numbers = {:?}", numbers);
}
