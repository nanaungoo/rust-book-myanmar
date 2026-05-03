# အခန်း ၁၆.၁ - Thread များ

## Thread ဆိုတာ ဘာလဲ?

Thread (အမှာစာ) ဆိုတာ program ရဲ့ လုပ်ဆောင်ချက် တစ်ခု ဖြစ်ပါတယ်။ OS thread တွေက CPU core တွေပေါ်မှာ တစ်ပြိုင်နက် လုပ်ဆောင်ပါတယ်။

## Thread ဖန်တီးခြင်း

```rust
use std::thread;
use std::time::Duration;

fn main() {
    // thread အသစ် ဖန်တီးခြင်း
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("[Thread] လုပ်ဆောင်နေတယ်: {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });

    // main thread ကနေ လုပ်ဆောင်ချက်
    for i in 1..=3 {
        println!("[Main] လုပ်ဆောင်နေတယ်: {}", i);
        thread::sleep(Duration::from_millis(150));
    }

    // thread ပြီးတဲ့အထိ စောင့်ခြင်း
    handle.join().unwrap();
    println!("Thread ပြီးပြီ!");
}
```

## JoinHandle - Thread ပြီးမှ ဆက်လုပ်ခြင်း

```rust
use std::thread;

fn main() {
    let mut handles = vec![];

    for i in 0..5 {
        let handle = thread::spawn(move || {
            println!("Thread {} လုပ်ဆောင်နေတယ်", i);
            i * i // ရလဒ် ပြန်ပေး
        });
        handles.push(handle);
    }

    // thread အားလုံး ပြီးတဲ့အထိ စောင့်ပြီး ရလဒ် စုစည်း
    let results: Vec<i32> = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();

    println!("ရလဒ်များ: {:?}", results); // [0, 1, 4, 9, 16]
}
```

## Move Closure ဖြင့် Data ပို့ခြင်း

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3, 4, 5];

    // move closure ဖြင့် ownership ပို့ခြင်း
    let handle = thread::spawn(move || {
        println!("Thread ထဲမှာ data: {:?}", data);
        let sum: i32 = data.iter().sum();
        sum
    });

    // println!("{:?}", data); // Error! data ကို thread ထဲ ပို့ပြီးပြီ
    let result = handle.join().unwrap();
    println!("စုစုပေါင်း: {}", result); // 15
}
```

## Thread အများကြီး ဖန်တီးခြင်း

```rust
use std::thread;

fn main() {
    let num_threads = 4;
    let data_per_thread = 25;
    let mut handles = vec![];

    for thread_id in 0..num_threads {
        let start = thread_id * data_per_thread;
        let end = start + data_per_thread;

        let handle = thread::spawn(move || {
            let mut sum = 0;
            for i in start..end {
                sum += i;
            }
            println!("Thread {} ရဲ့ ပေါင်းလဒ်: {} ({}-{})", thread_id, sum, start, end - 1);
            sum
        });

        handles.push(handle);
    }

    let total: i32 = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .sum();

    println!("စုစုပေါင်း: {}", total); // 0+1+2+...+99 = 4950
}
```

## Thread::sleep နှင့် Yield

```rust
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let start = Instant::now();

    // thread::sleep - CPU ကို အနားပေးခြင်း
    let handle = thread::spawn(|| {
        thread::sleep(Duration::from_millis(500));
        println!("500ms ပြီးပြီ");
    });

    // thread::yield_now - CPU ကို လက်ရှိ slot ပြန်ပေးခြင်း
    thread::yield_now();

    handle.join().unwrap();
    println!("ကြာချိန်: {:?}", start.elapsed());
}
```

## Thread Builder - Thread အမည် ပေးခြင်း

```rust
use std::thread;

fn main() {
    // thread builder ဖြင့် အမည်ပေးခြင်း
    let builder = thread::Builder::new()
        .name("worker-1".to_string())
        .stack_size(4 * 1024 * 1024); // 4MB stack

    let handle = builder.spawn(|| {
        let current = thread::current();
        println!("Thread အမည်: {:?}", current.name());
        println!("Thread ID: {:?}", current.id());
    }).unwrap();

    handle.join().unwrap();
}
```

## Scoped Thread - Parent Scope က Variable သုံးခြင်း

```rust
use std::thread;

fn main() {
    let mut data = vec![1, 2, 3, 4, 5];
    let extra = 10;

    // scoped thread - parent scope က variable တွေ ကိုးကားနိုင်
    thread::scope(|s| {
        s.spawn(|| {
            println!("Thread 1: data = {:?}", data);
            println!("Thread 1: extra = {}", extra);
        });

        s.spawn(|| {
            println!("Thread 2: data = {:?}", data);
        });

        // scope ပြီးမှ ဆက်လုပ် (join အလိုအလျောက်)
    });

    // data ကို ပြန်သုံးနိုင်
    data.push(6);
    println!("Updated: {:?}", data);
}
```

## Thread Panic ကိုင်တွယ်ခြင်း

```rust
use std::thread;

fn main() {
    // panic ဖြစ်တဲ့ thread
    let handle = thread::spawn(|| {
        panic!("Thread ထဲမှာ error ဖြစ်တယ်!");
    });

    // join က Result ပြန်ပေး
    match handle.join() {
        Ok(_) => println!("Thread ပုံမှန် ပြီးတယ်"),
        Err(e) => println!("Thread panic ဖြစ်တယ်: {:?}", e),
    }

    println!("Main thread ဆက်လုပ်နေတယ်");
}
```

## လက်တွေ့ ဥပမာ - Parallel တွက်ချက်ခြင်း

```rust
use std::thread;

// ကြီးမားတဲ့ array ကို အပိုင်းခွဲပြီး တွက်ချက်ခြင်း
fn parallel_sum(data: &[i32], num_threads: usize) -> i32 {
    let chunk_size = (data.len() + num_threads - 1) / num_threads;
    let mut handles = vec![];

    for chunk in data.chunks(chunk_size) {
        // chunk ကို Vec အဖြစ် clone လုပ်ပြီး thread ထဲ ပို့
        let chunk = chunk.to_vec();
        let handle = thread::spawn(move || {
            chunk.iter().sum::<i32>()
        });
        handles.push(handle);
    }

    handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .sum()
}

fn main() {
    let data: Vec<i32> = (0..1000).collect();

    // single-thread
    let single_sum: i32 = data.iter().sum();

    // multi-thread
    let multi_sum = parallel_sum(&data, 4);

    assert_eq!(single_sum, multi_sum);
    println!("ပေါင်းလဒ်: {}", single_sum);
}
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - Thread ဖြင့် ရေတွက်ခြင်း
```rust
// thread ၃ ခု ဖန်တီးပြီး
// တစ်ခုချင်းစီက 1-1000 ပေါင်းပါ
// ရလဒ် ၃ ခု စုစည်းပြီး ပြပါ
```

### လေ့ကျင့်ခန်း ၂ - Parallel Prime Finder
```rust
// 1-10000 ထဲက prime ဂဏန်းတွေကို
// thread ၄ ခု ဖြင့် ရှာပါ
// အပိုင်းခွဲပြီး တစ်ပြိုင်နက် လုပ်ဆောင်ပါ
```

### လေ့ကျင့်ခန်း ၃ - Scoped Thread
```rust
// shared data ကို scoped thread ဖြင့်
// တစ်ပြိုင်နက် ဖတ်ပြီး ရလဒ် စုစည်းပါ
```

## အကျဉ်းချုပ်

- Thread တွေက CPU core တွေပေါ်မှာ တစ်ပြိုင်နက် လုပ်ဆောင်ပါတယ်
- `thread::spawn()` ဖြင့် thread အသစ် ဖန်တီးနိုင်ပါတယ်
- `join()` ဖြင့် thread ပြီးတဲ့အထိ စောင့်နိုင်ပါတယ်
- `move` closure ဖြင့် data ownership ကို thread ထဲ ပို့နိုင်ပါတယ်
- `thread::scope` ဖြင့် parent scope က variable တွေ ကိုးကားနိုင်ပါတယ်
- Rust က compile-time မှာ data race ကာကွယ်ပေးပါတယ်
