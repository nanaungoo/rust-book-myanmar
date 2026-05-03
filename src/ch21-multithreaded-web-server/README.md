# အခန်း ၂၁: Multithreaded Web Server

ဒီအခန်းမှာ Rust ဖြင့် thread pool သုံးတဲ့ web server တစ်ခု တည်ဆောက်ပါမည်။

## Web Server ရေးခြင်း

```rust
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn main() {
    // TCP listener ဖွင့်ပါ
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("Server စတင်ပြီ - http://127.0.0.1:7878");

    // connection တစ်ခုခုလာတိုင်း handle လုပ်ပါ
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        // thread အသစ်မှာ handle လုပ်ပါ
        thread::spawn(|| {
            handle_connection(stream);
        });
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();

    // HTTP request ကို ဖတ်ပါ
    let request = String::from_utf8_lossy(&buffer[..]);

    // route စစ်ဆေးပါ
    let (status, content) = if request.starts_with("GET / ") {
        ("200 OK", include_str!("index.html").to_string())
    } else if request.starts_with("GET /sleep") {
        thread::sleep(Duration::from_secs(5));
        ("200 OK", String::from("<h1>5 စက္ကန့် စောင့်ပြီးပြီ</h1>"))
    } else {
        ("404 NOT FOUND", String::from("<h1>404 - ရှာမတွေ့ပါ</h1>"))
    };

    // HTTP response ပြန်ပါ
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Length: {}\r\n\r\n{}",
        status,
        content.len(),
        content
    );

    stream.write(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
```

## Thread Pool

```rust
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers {
            println!("Worker {} ပိတ်ပါ", worker.id);
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let message = receiver.lock().unwrap().recv();

            match message {
                Ok(job) => {
                    println!("Worker {} အလုပ်လုပ်ပြီ", id);
                    job();
                }
                Err(_) => {
                    println!("Worker {} ရပ်ပြီ", id);
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}
```

## Final Server

```rust
use std::io::Read;
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}
```

## သင်ယူချက်များ

- **Threads**: concurrent execution
- **Channels**: thread များအကြား message ပို့ခြင်း
- **Mutex နှင့် Arc**: shared state manage လုပ်ခြင်း
- **Drop trait**: resource cleanup

## လေ့ကျင့်ခန်း

1. Web server ကို build ပြီး browser ဖြင့် test လုပ်ပါ
2. Thread pool size ပြောင်းကြည့်ပါ
3. Graceful shutdown feature ထည့်ပါ
