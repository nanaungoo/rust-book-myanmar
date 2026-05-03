# အခန်း ၁၇: Asynchronous Programming

**Asynchronous (အဆင့်မဲ့)** programming ဆိုတာ program ကို block မလုပ်ဘဲ concurrent အလုပ်လုပ်နိုင်တဲ့ နည်းလမ်းပါ။ Rust က `async` နှင့် `await` keywords တွေပေးပါတယ်။

## async/await အခြေခံ

```rust
// async function တစ်ခု Future return လုပ်ပါတယ်
async fn fetch_data() -> String {
    // ဒီမှာ async operation လုပ်ပါ
    String::from("ဒေတာရပြီ!")
}

async fn process() {
    let data = fetch_data().await; // await ဖြင့်ပြီးဆုံးတဲ့အထိ စောင့်ပါ
    println!("{}", data);
}
```

## Future ဆိုတာဘာလဲ

```rust
// Future trait က lazy evaluation ဖြစ်ပါတယ်
// .await မခေါ်ရင် အလုပ်မလုပ်ပါဘူး
use std::future::Future;

async fn hello() -> &'static str {
    "မင်္ဂလာပါ"
}

#[tokio::main] // async runtime လိုအပ်ပါတယ်
async fn main() {
    let greeting = hello().await;
    println!("{}", greeting);
}
```

## tokio Runtime

```toml
# Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

```rust
use tokio::time::{sleep, Duration};

async fn task(name: &str, delay: u64) {
    sleep(Duration::from_millis(delay)).await;
    println!("{} ပြီးပြီ!", name);
}

#[tokio::main]
async fn main() {
    // sequential
    task("အလုပ်၁", 1000).await;
    task("အလုပ်၂", 500).await;

    // concurrent - tokio::join!
    let (a, b) = tokio::join!(
        task("အလုပ်၁", 1000),
        task("အလုပ်၂", 500),
    );
}
```

## Spawn Tasks

```rust
use tokio::task;

#[tokio::main]
async fn main() {
    let mut handles = vec![];

    for i in 0..5 {
        let handle = task::spawn(async move {
            println!("Task {} စတင်ပြီ", i);
            i * 2
        });
        handles.push(handle);
    }

    for handle in handles {
        let result = handle.await.unwrap();
        println!("ရလဒ်: {}", result);
    }
}
```

## Streams

```rust
use tokio_stream::StreamExt;
use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() {
    let mut stream = tokio_stream::iter(vec![1, 2, 3, 4, 5]);

    while let Some(value) = stream.next().await {
        println!("Value: {}", value);
    }
}
```

## လေ့ကျင့်ခန်း

1. async function ၂ ခုရေးပြီး `tokio::join!` ဖြင့် concurrent run လုပ်ပါ
2. `tokio::spawn` ဖြင့် task ၁၀ ခု ပြေးပါ
3. async loop တစ်ခုရေးပါ
