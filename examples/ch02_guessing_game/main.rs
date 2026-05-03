// ============================================================
// အခန်း ၂ - Guessing Game (ဂဏန်းခန့်မှန်းဂိမ်း)
// std::io အသုံးပြုပြီး user input ဖတ်နည်း
// ============================================================
// ဒီ program မှာ သုံးစွဲသူက ဂဏန်းတစ်ခုခန့်မှန်းရပါမယ်

use std::io;
use std::cmp::Ordering;

fn main() {
    println!("=== ဂဏန်းခန့်မှန်းဂိမ်း ===");
    println!("၁ မှ ၁၀၀ အတွင်း ဂဏန်းတစ်ခုကို ခန့်မှန်းပါ!");

    // ကြိုတင်သတ်မှတ်ထားတဲ့ အဖြေ (rand crate မပါဘဲ)
    // စစချင်း ၄၂ ကို အဖြေအဖြစ်ထားပါတယ်
    let secret_number: u32 = 42;
    let mut attempts = 0u32; // ကြိုးစားချက်အရေအတွက်

    loop {
        println!("\nဂဏန်းတစ်ခုထည့်ပါ:");

        // String အသစ်ဖန်တီးပြီး user input ကိုဖတ်ပါ
        let mut guess = String::new();

        // stdin() ဖြင့် input ဖတ်ပြီး read_line ဖြင့် line တစ်ကြောင်းဖတ်ပါ
        io::stdin()
            .read_line(&mut guess)
            .expect("input ဖတ်ရာမှာ အမှားဖြစ်ပါတယ်");

        // String ကို u32 ပြောင်းပါ (trim ဖြင့် newline ဖယ်ရှားပြီး)
        // parse() သည် Result type ပြန်ပေးပါတယ်
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,    // အောင်မြင်ရင် number ပြန်ပေး
            Err(_) => {
                println!("ကျေးဇူးပြု၍ ဂဏန်းတစ်ခုထည့်ပါ!");
                continue; // loop ထဲပြန်ဝင်
            }
        };

        attempts += 1; // ကြိုးစားချက်တိုးပါ

        // Ordering enum ဖြင့် နှိုင်းယှဉ်ပါ
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("နည်းသေးတယ်! ပိုကြီးတဲ့ဂဏန်းထည့်ပါ"),
            Ordering::Greater => println!("များသွားတယ်! ပိုငယ်တဲ့ဂဏန်းထည့်ပါ"),
            Ordering::Equal => {
                println!("🎉 မှန်ပါတယ်! အဖြေက {} ဖြစ်ပါတယ်", secret_number);
                println!("{} ကြိမ်ဖြင့် ခန့်မှန်းနိုင်ခဲ့ပါတယ်", attempts);
                break; // loop မှထွက်
            }
        }
    }
}
