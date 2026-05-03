// အခန်း ၁၆: Mutex<T> နှင့် Arc<T> - Shared State
// Thread-safe shared data

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // ===== Mutex basics =====
    // Mutex က data ကို lock ဖြင့် ကာကွယ်ပါတယ်
    let m = Mutex::new(5);

    {
        // lock() က data ကို access လုပ်ခွင့်ပေးပါတယ်
        let mut num = m.lock().unwrap();
        *num = 10;
        println!("num = {}", num);
    } // lock က scope ပြီးရင် auto-release ဖြစ်ပါတယ်

    println!("mutex = {:?}", m);

    // ===== Arc<T> - Atomic Reference Counting =====
    // Rc<T> က thread-safe မဟုတ်ပါဘူး
    // Arc<T> က thread-safe reference counting ပါ

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    // thread အားလုံးပြီးတဲ့အထိ စောင့်ပါ
    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final counter = {}", *counter.lock().unwrap()); // 10

    // ===== Shared Vec =====
    let data = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    for i in 0..5 {
        let data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let mut vec = data.lock().unwrap();
            vec.push(i);
            println!("Thread {} ထည့်ပြီ, vec = {:?}", i, *vec);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final data = {:?}", *data.lock().unwrap());

    // ===== Deadlock ရှောင်ခြင်း =====
    // Mutex ၂ ခုကို တစ်ပြိုင်နက် lock လုပ်ရင် deadlock ဖြစ်နိုင်ပါတယ်
    // ဖြေရှင်းနည်း: lock order ကို အမြဲတူညီအောင် ထားပါ

    let a = Arc::new(Mutex::new(1));
    let b = Arc::new(Mutex::new(2));

    let a1 = Arc::clone(&a);
    let b1 = Arc::clone(&b);

    let handle = thread::spawn(move || {
        // အမြဲ a ကို အရင် lock လုပ်ပါ
        let mut num_a = a1.lock().unwrap();
        let mut num_b = b1.lock().unwrap();
        *num_a += 10;
        *num_b += 20;
        println!("thread: a={}, b={}", *num_a, *num_b);
    });

    // main thread ကလည်း တူညီတဲ့ order ဖြင့် lock လုပ်ပါ
    let mut num_a = a.lock().unwrap();
    let mut num_b = b.lock().unwrap();
    *num_a += 1;
    *num_b += 2;
    println!("main: a={}, b={}", *num_a, *num_b);

    drop(num_a);
    drop(num_b);

    handle.join().unwrap();
}
