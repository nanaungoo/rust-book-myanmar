// ============================================================
// အခန်း ၃ - Control Flow (ထိန်းချုပ်ရေးစီးကြောင်း)
// if/else, loop, while, for, break with values
// ============================================================

fn main() {
    // ---- if / else ----
    let number = 7;
    if number % 2 == 0 {
        println!("{} သည် စုံကိန်းဖြစ်သည်", number);
    } else {
        println!("{} သည် မကိန်းဖြစ်သည်", number);
    }

    // if-else if-else chain
    let score = 85;
    let grade = if score >= 90 {
        "A" // expression အဖြစ်သုံးနိုင်
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else {
        "F"
    };
    println!("{} မှတ် → grade {}", score, grade);

    // ---- loop - ထပ်ခါထပ်ခါလုပ်ခြင်း ----
    println!("\n--- loop ဖြင့် break value ---");
    let mut counter = 0;
    // loop မှ break ဖြင့် value ပြန်နိုင်
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // value ဖြင့် break
        }
    };
    println!("loop result = {}", result);

    // nested loop with labels
    println!("\n--- nested loop with labels ---");
    let mut found = (0, 0);
    'outer: for i in 0..5 {
        for j in 0..5 {
            if i * j == 6 {
                found = (i, j);
                break 'outer; // label ဖြင့် outer loop ကို break
            }
        }
    }
    println!("found: {} × {} = 6", found.0, found.1);

    // ---- while loop ----
    println!("\n--- while loop ---");
    let mut n = 1;
    while n < 1000 {
        n *= 2;
    }
    println!("2 ၏ power: {}", n);

    // while ဖြင့် array ကို iterate
    let arr = [10, 20, 30, 40, 50];
    let mut idx = 0;
    while idx < arr.len() {
        println!("arr[{}] = {}", idx, arr[idx]);
        idx += 1;
    }

    // ---- for loop (အသုံးအများဆုံး) ----
    println!("\n--- for loop ---");
    // range ဖြင့်
    for i in 1..=5 {
        println!("i = {}", i);
    }

    // array iteration
    println!("\n--- array for loop ---");
    let fruits = ["သစ်သီး", "ငှက်ပျော", "လိမ္မော်"];
    for (index, fruit) in fruits.iter().enumerate() {
        println!("{}: {}", index + 1, fruit);
    }

    // reverse range
    println!("\n--- countdown ---");
    for i in (1..=5).rev() {
        print!("{}... ", i);
    }
    println!("စတင်!");

    // ---- loop + continue ----
    println!("\n--- continue (စုံကိန်းများသာ) ---");
    for i in 1..=10 {
        if i % 2 != 0 {
            continue; // မကိန်းကိုကျော်
        }
        print!("{} ", i);
    }
    println!();
}
