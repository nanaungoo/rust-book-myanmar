# အခန်း ၁၆.၂ - Message Passing (ချယ်နယ်)

## Message Passing ဆိုတာ ဘာလဲ?

Message passing ဆိုတာ thread တွေကြားမှာ **channel** (ချယ်နယ်) ကတစ်ဆင့် message တွေ ပို့ခြင်း ဖြစ်ပါတယ်။ Go ဘာသာစကားရဲ့ "Do not communicate by sharing memory; instead, share memory by communicating" ဆိုတဲ့ philosophy ကို Rust မှာလည်း သုံးနိုင်ပါတယ်။

## Channel ဖန်တီးခြင်း

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // channel ဖန်တီးခြင်း (tx = sender, rx = receiver)
    let (tx, rx) = mpsc::channel();

    // sender thread
    thread::spawn(move || {
        let message = String::from("မင်္ဂလာပါ!");
        tx.send(message).unwrap();
        println!("Message ပို့ပြီးပြီ");
        // println!("{}", message); // Error! move ဖြစ်ပြီ
    });

    // receiver - main thread
    let received = rx.recv().unwrap();
    println!("ရရှိတယ်: {}", received);
}
```

## Multiple Messages ပို့ခြင်း

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let messages = vec![
            String::from("ပထမ message"),
            String::from("ဒုတိယ message"),
            String::from("တတိယ message"),
            String::from("နောက်ဆုံး message"),
        ];

        for msg in messages {
            tx.send(msg).unwrap();
            thread::sleep(Duration::from_millis(200));
        }
        println!("Messages အားလုံး ပို့ပြီးပြီ");
    });

    // receiver က message တွေ တစ်ခုချင်း ဖတ်ခြင်း
    for received in rx {
        println!("ရရှိတယ်: {}", received);
    }
}
```

## Multiple Sender - Sender အများကြီး

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut handles = vec![];

    // sender ၃ ခု ဖန်တီးခြင်း
    for id in 0..3 {
        let tx_clone = tx.clone(); // sender clone
        let handle = thread::spawn(move || {
            let msg = format!("Thread {} က message", id);
            tx_clone.send(msg).unwrap();
        });
        handles.push(handle);
    }

    // original sender ကို drop (channel ပိတ်ဖို့)
    drop(tx);

    // messages အားလုံး လက်ခံခြင်း
    for received in rx {
        println!("ရရှိတယ်: {}", received);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

## recv() vs try_recv()

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        tx.send("delayed message").unwrap();
    });

    // recv() - blocking (စောင့်ပြီး ဖတ်)
    // let msg = rx.recv().unwrap();

    // try_recv() - non-blocking (ချက်ချင်း ပြန်)
    loop {
        match rx.try_recv() {
            Ok(msg) => {
                println!("ရရှိတယ်: {}", msg);
                break;
            }
            Err(mpsc::TryRecvError::Empty) => {
                println!("Message မရောက်သေးဘူး...");
                thread::sleep(Duration::from_millis(200));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                println!("Channel ပိတ်သွားပြီ");
                break;
            }
        }
    }
}
```

## recv_timeout()

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        thread::sleep(Duration::from_secs(2));
        tx.send("နောက်ကျ message").unwrap();
    });

    // timeout ဖြင့် စောင့်ခြင်း
    match rx.recv_timeout(Duration::from_secs(1)) {
        Ok(msg) => println!("ရရှိတယ်: {}", msg),
        Err(_) => println!("1 စက္ကန့် စောင့်ပြီး timeout ဖြစ်တယ်"),
    }

    // ထပ်စောင့်ကြည့်ခြင်း
    match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(msg) => println!("ရရှိတယ်: {}", msg),
        Err(_) => println!("Timeout ဖြစ်တယ်"),
    }
}
```

## Struct ဖြင့် Message ပို့ခြင်း

```rust
use std::sync::mpsc;
use std::thread;

// message type သတ်မှတ်ခြင်း
enum Command {
    Add { name: String, score: f64 },
    Print,
    Quit,
}

fn main() {
    let (tx, rx) = mpsc::channel();

    // worker thread
    let handle = thread::spawn(move || {
        let mut records: Vec<(String, f64)> = Vec::new();

        for cmd in rx {
            match cmd {
                Command::Add { name, score } => {
                    records.push((name, score));
                    println!("ထည့်ပြီး: {} = {}", records.last().unwrap().0, score);
                }
                Command::Print => {
                    println!("--- စာရင်း ---");
                    for (name, score) in &records {
                        println!("  {}: {}", name, score);
                    }
                }
                Command::Quit => {
                    println!("Worker ပိတ်နေတယ်...");
                    break;
                }
            }
        }
    });

    // commands ပို့ခြင်း
    tx.send(Command::Add { name: "မောင်".into(), score: 85.0 }).unwrap();
    tx.send(Command::Add { name: "မြင့်".into(), score: 92.0 }).unwrap();
    tx.send(Command::Print).unwrap();
    tx.send(Command::Quit).unwrap();

    handle.join().unwrap();
}
```

## Sync Channel - Bounded Channel

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    // sync_channel - buffer size ကန့်သတ်ထားတယ်
    let (tx, rx) = mpsc::sync_channel(2); // buffer 2 ခု

    let handle = thread::spawn(move || {
        for i in 0..5 {
            println!("ပို့နေတယ်: {}", i);
            tx.send(i).unwrap(); // buffer ပြည့်ရင် စောင့်မယ်
            println!("ပို့ပြီး: {}", i);
        }
    });

    thread::sleep(Duration::from_millis(100));

    for _ in 0..5 {
        let val = rx.recv().unwrap();
        println!("ရရှိတယ်: {}", val);
        thread::sleep(Duration::from_millis(200)); // နှေးနှေး ဖတ်
    }

    handle.join().unwrap();
}
```

## လက်တွေ့ ဥပမာ - Log Collector

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[derive(Debug)]
enum LogLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug)]
struct LogMessage {
    level: LogLevel,
    message: String,
    thread_id: usize,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut handles = vec![];

    // log collector thread
    let collector = thread::spawn(move || {
        let mut logs = Vec::new();
        for log in rx {
            logs.push(log);
        }
        println!("\n=== Log Summary ===");
        println!("Total logs: {}", logs.len());
        for log in &logs {
            println!("[{:?}] Thread {}: {}", log.level, log.thread_id, log.message);
        }
    });

    // worker threads
    for id in 0..3 {
        let tx_clone = tx.clone();
        let handle = thread::spawn(move || {
            for i in 0..3 {
                let log = LogMessage {
                    level: if i % 2 == 0 { LogLevel::Info } else { LogLevel::Warning },
                    message: format!("Operation {}", i),
                    thread_id: id,
                };
                tx_clone.send(log).unwrap();
                thread::sleep(Duration::from_millis(100));
            }
        });
        handles.push(handle);
    }

    // threads ပြီးတဲ့အထိ စောင့်ပြီး channel ပိတ်
    for handle in handles {
        handle.join().unwrap();
    }
    drop(tx);

    collector.join().unwrap();
}
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - Producer-Consumer
```rust
// producer thread ၂ ခု ဖန်တီးပြီး
// consumer thread ၁ ခုက ရလဒ် စုစည်းပါ
// channel ဖြင့် ဆက်သွယ်ပါ
```

### လေ့ကျင့်ခန်း ၂ - Request-Response
```rust
// request-response pattern ရေးပါ:
// client thread က request ပို့
// server thread က response ပြန်
// ကိုယ်ပိုင် channel pair ဖန်တီးပါ
```

### လေ့ကျင့်ခန်း ၃ - Fan-out Fan-in
```rust
// fan-out: task တွေကို worker thread များထံ ဖြန့်ဝေ
// fan-in: ရလဒ်တွေကို collector thread ထံ စုစည်း
// 4 worker thread ဖြင့် parallel တွက်ချက်ပါ
```

## အကျဉ်းချုပ်

- `mpsc::channel()` ဖြင့် multiple-producer, single-consumer channel ဖန်တီးနိုင်ပါတယ်
- `send()` ဖြင့် message ပို့ပြီး `recv()` ဖြင့် လက်ခံနိုင်ပါတယ်
- `clone()` ဖြင့် sender အများကြီး ဖန်တီးနိုင်ပါတယ်
- `try_recv()` နှင့် `recv_timeout()` ဖြင့် non-blocking ဖတ်နိုင်ပါတယ်
- `sync_channel()` ဖြင့် bounded channel ဖန်တီးနိုင်ပါတယ်
- Sender အားလုံး drop ဖြစ်မှ channel ပိတ်ပါတယ်
