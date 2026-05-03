// အခန်း ၁၆: Channels - ချယ်နယ်
// Thread များအကြား message ပို့ခြင်း

use std::sync::mpsc; // multi-producer, single-consumer
use std::thread;
use std::time::Duration;

fn main() {
    // ===== Basic channel =====
    // channel ဖွင့်ပါ - (sender, receiver)
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let message = String::from("မင်္ဂလာပါ!");
        tx.send(message).unwrap();
        // println!("{}", message); // ❌ ownership transfer ဖြစ်သွားပြီ
    });

    // receiver က message ကို စောင့်ယူပါတယ်
    let received = rx.recv().unwrap();
    println!("ရရှိပြီ: {}", received);

    // ===== Multiple messages =====
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let messages = vec![
            String::from("ပထမ"),
            String::from("ဒုတိယ"),
            String::from("တတိယ"),
        ];

        for msg in messages {
            tx.send(msg).unwrap();
            thread::sleep(Duration::from_millis(200));
        }
    });

    // receiver ကို iterator အဖြစ် သုံးနိုင်ပါတယ်
    for received in rx {
        println!("ရရှိ: {}", received);
    }

    // ===== Multiple producers =====
    let (tx, rx) = mpsc::channel();

    // producer ၁
    let tx1 = tx.clone();
    thread::spawn(move || {
        let messages = vec!["tx1: ပထမ", "tx1: ဒုတိယ"];
        for msg in messages {
            tx1.send(String::from(msg)).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    // producer ၂
    thread::spawn(move || {
        let messages = vec!["tx2: ပထမ", "tx2: ဒုတိယ"];
        for msg in messages {
            tx.send(String::from(msg)).unwrap();
            thread::sleep(Duration::from_millis(150));
        }
    });

    // drop original tx so channel closes when producers finish
    drop(tx);

    for received in rx {
        println!("ရရှိ: {}", received);
    }

    // ===== try_recv - non-blocking =====
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(500));
        tx.send("delayed message").unwrap();
    });

    // immediately check
    match rx.try_recv() {
        Ok(msg) => println!("ရရှိ: {}", msg),
        Err(mpsc::TryRecvError::Empty) => println!("မရသေးပါ"),
        Err(mpsc::TryRecvError::Disconnected) => println!("channel ပိတ်သွားပြီ"),
    }

    thread::sleep(Duration::from_millis(600));

    match rx.try_recv() {
        Ok(msg) => println!("ရရှိ: {}", msg),
        Err(_) => println!("မရပါ"),
    }
}
