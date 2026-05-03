// အခန်း ၁၆: Threads - အမှာစာများ
// OS thread များဖြင့် concurrent execution

use std::thread;
use std::time::Duration;

fn main() {
    // ===== thread::spawn =====
    // thread အသစ်တစ်ခုဖန်တီးပါ
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("spawned thread: {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });

    // main thread ကလည်း အလုပ်လုပ်ပါတယ်
    for i in 1..=3 {
        println!("main thread: {}", i);
        thread::sleep(Duration::from_millis(150));
    }

    // thread ပြီးတဲ့အထိ စောင့်ပါ
    handle.join().unwrap();
    println!("thread ပြီးပြီ!");

    // ===== move closure =====
    let data = vec![1, 2, 3];

    // move keyword က data ရဲ့ ownership ကို thread ထဲ ပို့ပါတယ်
    let handle = thread::spawn(move || {
        println!("data from thread: {:?}", data);
    });

    // println!("{:?}", data); // ❌ data ကို main thread မှာ သုံးလို့မရတော့ပါ
    handle.join().unwrap();

    // ===== Multiple threads =====
    let mut handles = vec![];

    for i in 0..5 {
        let handle = thread::spawn(move || {
            println!("Thread {} စတင်ပြီ", i);
            thread::sleep(Duration::from_millis(50 * i));
            println!("Thread {} ပြီးပြီ", i);
            i * 10 // thread က value return လုပ်နိုင်ပါတယ်
        });
        handles.push(handle);
    }

    // thread အားလုံးပြီးတဲ့အထိ စောင့်ပြီး result စုပါ
    let results: Vec<u64> = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();

    println!("results: {:?}", results);

    // ===== Thread count =====
    println!("available cores: {}", thread::available_parallelism().map(|n| n.get()).unwrap_or(1));
}
