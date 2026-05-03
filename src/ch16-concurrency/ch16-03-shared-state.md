# အခန်း ၁၆.၃ - Shared State (မျှဝေသုံး အခြေအနေ)

## Shared State ဆိုတာ ဘာလဲ?

Shared state ဆိုတာ thread တွေကြားမှာ data ကို **မျှဝေသုံးစွဲခြင်း** ဖြစ်ပါတယ်။ Message passing နဲ့ မတူတဲ့အချက်က data ကို ပို့တာ မဟုတ်ဘဲ တူညီတဲ့ memory ကို ကိုးကားပြီး သုံးတာပါ။

## Mutex<T> - Mutual Exclusion

Mutex (မျူတက်စ်) ဆိုတာ data ကို **တစ်ချိန်တည်းမှာ thread တစ်ခုတည်း** ကသာ ပြင်ဆင်နိုင်အောင် ကန့်သတ်ပေးတဲ့ mechanism ဖြစ်ပါတယ်။

```rust
use std::sync::Mutex;

fn main() {
    // Mutex ဖြင့် data ကာကွယ်ခြင်း
    let counter = Mutex::new(0);

    {
        // lock ယူပြီး data ပြင်ဆင်ခြင်း
        let mut num = counter.lock().unwrap();
        *num += 1;
        println!("Counter: {}", *num); // 1
    } // lock ဒီမှာ ပြန်လွှတ်

    {
        let mut num = counter.lock().unwrap();
        *num += 1;
        println!("Counter: {}", *num); // 2
    }

    println!("Final: {:?}", counter); // Mutex { data: 2 }
}
```

## Mutex ဖြင့် Thread များကြား မျှဝေခြင်း

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Arc (Atomic Reference Counting) ဖြင့် thread-safe sharing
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

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final counter: {}", *counter.lock().unwrap()); // 10
}
```

## Arc<T> - Atomic Reference Counting

`Arc<T>` က `Rc<T>` ရဲ့ thread-safe version ဖြစ်ပါတယ်။ Atomic operation တွေ သုံးပြီး reference count ကို စီမံပေးပါတယ်။

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    // thread ၃ ခုဖြင့် data ထည့်ခြင်း
    for i in 0..3 {
        let data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let mut vec = data.lock().unwrap();
            vec.push(i * 10);
            println!("Thread {} ထည့်ပြီး: {:?}", i, *vec);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final data: {:?}", *data.lock().unwrap());
}
```

## Deadlock - သေဆုံးခြင်း

Deadlock ဆိုတာ thread တွေ အပြန်အလှန် စောင့်ရင်း ဘယ်တော့မှ မပြီးတဲ့ အခြေအနေ ဖြစ်ပါတယ်။

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let lock_a = Arc::new(Mutex::new(0));
    let lock_b = Arc::new(Mutex::new(0));

    let a1 = Arc::clone(&lock_a);
    let b1 = Arc::clone(&lock_b);

    // ⚠️ Deadlock ဖြစ်နိုင်တယ်!
    // Thread 1: lock_a -> lock_b
    // Thread 2: lock_b -> lock_a

    // ဒီ code က deadlock ဖြစ်နိုင်တယ်
    // ရှောင်ရန်: lock order တူညီအောင် ယူပါ

    // ✅ မှန်ကန်တဲ့ နည်းလမ်း:
    // thread နှစ်ခုလုံး lock_a ကို အရင်ယူပြီး နောက်မှ lock_b ယူ
}
```

## RwLock<T> - Read-Write Lock

```rust
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    let data = Arc::new(RwLock::new(vec![1, 2, 3]));
    let mut handles = vec![];

    // reader thread များ - တစ်ပြိုင်နက် ဖတ်နိုင်
    for i in 0..3 {
        let data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let vec = data.read().unwrap();
            println!("Reader {}: {:?}", i, *vec);
        });
        handles.push(handle);
    }

    // writer thread - တစ်ခုတည်း ပြင်ဆင်နိုင်
    {
        let data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let mut vec = data.write().unwrap();
            vec.push(4);
            println!("Writer ထည့်ပြီး: {:?}", *vec);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

## Send နှင့် Sync Trait

```rust
// Send - thread ကြား ownership လွှဲနိုင်တဲ့ type
// Sync - thread ကြား reference မျှဝေနိုင်တဲ့ type

// အများစုသော type တွေက Send + Sync ဖြစ်ပါတယ်
// Rc<T> က Send မဟုတ် (atomic မဟုတ်လို့)
// RefCell<T> က Sync မဟုတ်

use std::sync::Arc;
use std::thread;

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    // Send + Sync type များ
    assert_send::<i32>();
    assert_send::<String>();
    assert_send::<Vec<i32>>();
    assert_sync::<i32>();
    assert_sync::<Arc<i32>>();

    // Rc<T> က Send မဟုတ် (compile error ဖြစ်မယ်)
    // assert_send::<std::rc::Rc<i32>>();

    println!("Send/Sync check passed!");
}
```

## လက်တွေ့ ဥပမာ - Thread-safe Counter

```rust
use std::sync::{Arc, Mutex};
use std::thread;

struct ThreadSafeCounter {
    count: Arc<Mutex<u64>>,
}

impl ThreadSafeCounter {
    fn new() -> Self {
        ThreadSafeCounter {
            count: Arc::new(Mutex::new(0)),
        }
    }

    fn increment(&self) {
        let mut count = self.count.lock().unwrap();
        *count += 1;
    }

    fn get(&self) -> u64 {
        *self.count.lock().unwrap()
    }
}

fn main() {
    let counter = Arc::new(ThreadSafeCounter::new());
    let mut handles = vec![];

    for _ in 0..100 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                counter.increment();
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", counter.get()); // 100000
}
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - Thread-safe HashMap
```rust
// Arc<Mutex<HashMap<String, i32>>> သုံးပြီး
// thread-safe map ရေးပါ
// thread အများကြီးဖြင့် တစ်ပြိုင်နက် ထည့်/ဖတ် ပါ
```

### လေ့ကျင့်ခန်း ၂ - Read-Write Pattern
```rust
// RwLock သုံးပြီး cache system ရေးပါ:
// - reader များ: cache ကနေ ဖတ်
// - writer: cache ထဲ ထည့်/ပြင်
// - reader အများကြီး တစ်ပြိုင်နက် ဖတ်နိုင်
```

### လေ့ကျင့်ခန်း ၃ - Producer-Consumer with Shared State
```rust
// Arc<Mutex<VecDeque>> သုံးပြီး
// producer-consumer queue ရေးပါ
// producer thread က ထည့် consumer thread က ယူ
```

## အကျဉ်းချုပ်

- `Mutex<T>` က data ကို thread-safe ဖြစ်အောင် ကာကွယ်ပေးပါတယ်
- `Arc<T>` က thread-safe reference counting ပေးပါတယ်
- `RwLock<T>` က multiple reader, single writer ခွင့်ပြုပါတယ်
- Deadlock ရှောင်ရန် lock order ကို တူညီအောင် ယူပါ
- `Send` trait က ownership transfer, `Sync` trait က reference sharing ကို ကိုင်တွယ်ပါတယ်
