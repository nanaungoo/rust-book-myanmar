# အခန်း ၁၅.၃ - Drop Trait

## Drop Trait ဆိုတာ ဘာလဲ?

`Drop` trait က value တစ်ခု scope ကနေ ထွက်တဲ့အခါ run ဖြစ်တဲ့ cleanup code ကို သတ်မှတ်ပေးပါတယ်။ RAII (Resource Acquisition Is Initialization) pattern ရဲ့ အဓိက အစိတ်အပိုင်း ဖြစ်ပါတယ်။

## Drop Trait အခြေခံ

```rust
// Drop trait implement လုပ်ခြင်း
struct DatabaseConnection {
    connection_string: String,
}

impl DatabaseConnection {
    fn new(conn_str: &str) -> Self {
        println!("[DB] ချိတ်ဆက်နေတယ်: {}", conn_str);
        DatabaseConnection {
            connection_string: String::from(conn_str),
        }
    }

    fn query(&self, sql: &str) {
        println!("[DB] query run: {}", sql);
    }
}

// Drop trait - scope ထဲက ထွက်တဲ့အခါ ချိတ်ဆက်ခြင်း ပိတ်
impl Drop for DatabaseConnection {
    fn drop(&mut self) {
        println!("[DB] ချိတ်ဆက်ခြင်း ပိတ်နေတယ်: {}", self.connection_string);
    }
}

fn main() {
    println!("--- function စတယ် ---");

    {
        let conn = DatabaseConnection::new("localhost:5432");
        conn.query("SELECT * FROM users");
        println!("--- scope ပြီးတော့မယ် ---");
    } // conn.drop() ဒီမှာ run ဖြစ်မယ်

    println!("--- function ပြီးတယ် ---");
}
```

Output:
```
--- function စတယ် ---
[DB] ချိတ်ဆက်နေတယ်: localhost:5432
[DB] query run: SELECT * FROM users
--- scope ပြီးတော့မယ် ---
[DB] ချိတ်ဆက်ခြင်း ပိတ်နေတယ်: localhost:5432
--- function ပြီးတယ် ---
```

## Drop Order - ဖျက်ပစ်ပုံ အစီအစဉ်

```rust
// Drop order လေ့လာခြင်း
struct Droppable {
    name: String,
}

impl Drop for Droppable {
    fn drop(&mut self) {
        println!("Dropping: {}", self.name);
    }
}

fn main() {
    let a = Droppable { name: String::from("ပထမ") };
    let b = Droppable { name: String::from("ဒုတိယ") };
    let c = Droppable { name: String::from("တတိယ") };

    println!("--- variables ဖန်တီးပြီး ---");
    // LIFO order: ဖန်တီးတဲ့ ပြောင်းပြန်အတိုင်း drop ဖြစ်မယ်
}
// Output:
// --- variables ဖန်တီးပြီး ---
// Dropping: တတိယ
// Dropping: ဒုတိယ
// Dropping: ပထမ
```

## std::mem::drop - စောစော ဖျက်ခြင်း

```rust
// std::mem::drop ဖြင့် scope မပြီးခင် ဖျက်ခြင်း
struct Lock {
    name: String,
}

impl Lock {
    fn acquire(name: &str) -> Self {
        println!("[Lock] {} ကို ယူထားတယ်", name);
        Lock { name: String::from(name) }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        println!("[Lock] {} ကို ပြန်လွှတ်တယ်", self.name);
    }
}

fn main() {
    let lock = Lock::acquire("mutex_1");
    println!("lock သုံးနေတယ်...");

    // scope မပြီးခင် စောစော drop လုပ်ခြင်း
    drop(lock); // std::mem::drop ခေါ်တာ

    println!("lock ပြန်လွှတ်ပြီးပြီ");
    // println!("{}", lock.name); // Error! lock drop ဖြစ်ပြီ
}
```

## File Handle ဥပမာ

```rust
use std::fs::File;
use std::io::Write;

// File wrapper - drop အခါ အလုပ်လုပ်ပေးတယ်
struct SafeFile {
    file: File,
    path: String,
}

impl SafeFile {
    fn create(path: &str) -> std::io::Result<Self> {
        let file = File::create(path)?;
        println!("[File] ဖွင့်နေတယ်: {}", path);
        Ok(SafeFile {
            file,
            path: String::from(path),
        })
    }

    fn write_line(&mut self, content: &str) -> std::io::Result<()> {
        writeln!(self.file, "{}", content)
    }
}

impl Drop for SafeFile {
    fn drop(&mut self) {
        // file ကို flush လုပ်ပြီး ပိတ်
        let _ = self.file.flush();
        println!("[File] ပိတ်နေတယ်: {}", self.path);
    }
}

fn main() -> std::io::Result<()> {
    let mut f = SafeFile::create("test.txt")?;
    f.write_line("မင်္ဂလာပါ")?;
    f.write_line("Rust Myanmar")?;
    // f.drop() ဒီမှာ run ဖြစ်ပြီး file ပိတ်မယ်
    Ok(())
}
```

## Resource Management Pattern

```rust
// RAII pattern - resource management
struct Timer {
    name: String,
    start: std::time::Instant,
}

impl Timer {
    fn new(name: &str) -> Self {
        println!("[Timer] '{}' စတယ်", name);
        Timer {
            name: String::from(name),
            start: std::time::Instant::now(),
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        println!("[Timer] '{}' ပြီးတယ် - {:.2?}", self.name, elapsed);
    }
}

fn main() {
    let _timer = Timer::new("main_process");

    // အလုပ်လုပ်ခြင်း
    let mut sum = 0;
    for i in 0..1000000 {
        sum += i;
    }
    println!("Sum: {}", sum);

    // _timer.drop() ဒီမှာ run ဖြစ်ပြီး elapsed time ပြမယ်
}
```

## Drop နှင့် Rc - ပေါင်းစပ်သုံးခြင်း

```rust
use std::rc::Rc;
use std::cell::RefCell;

// မျှဝေသုံး resource
struct SharedBuffer {
    data: RefCell<Vec<String>>,
}

impl SharedBuffer {
    fn new() -> Rc<Self> {
        Rc::new(SharedBuffer {
            data: RefCell::new(Vec::new()),
        })
    }

    fn add(&self, item: &str) {
        self.data.borrow_mut().push(String::from(item));
    }

    fn dump(&self) {
        for item in self.data.borrow().iter() {
            println!("  - {}", item);
        }
    }
}

impl Drop for SharedBuffer {
    fn drop(&mut self) {
        println!("[SharedBuffer] ဖျက်နေတယ် ({} items)", self.data.borrow().len());
    }
}

fn main() {
    let buf = SharedBuffer::new();

    {
        let buf1 = Rc::clone(&buf);
        buf1.add("ပထမ");
        buf1.add("ဒုတိယ");
    } // buf1 drop, but reference count > 0

    {
        let buf2 = Rc::clone(&buf);
        buf2.add("တတိယ");
    } // buf2 drop, but reference count > 0

    println!("Data:");
    buf.dump();

    println!("Reference count: {}", Rc::strong_count(&buf));
} // buf drop, reference count = 0, SharedBuffer drop ဖြစ်မယ်
```

## Drop မလုပ်ခင် စစ်ဆေးခြင်း

```rust
struct Connection {
    id: u32,
    is_connected: bool,
}

impl Connection {
    fn new(id: u32) -> Self {
        println!("[Conn #{}] ချိတ်ဆက်တယ်", id);
        Connection { id, is_connected: true }
    }

    fn disconnect(&mut self) {
        if self.is_connected {
            println!("[Conn #{}] ပိတ်တယ်", self.id);
            self.is_connected = false;
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // drop မှာ စစ်ဆေးပြီး disconnect
        if self.is_connected {
            println!("[Conn #{}] auto-disconnect", self.id);
            self.is_connected = false;
        }
    }
}

fn main() {
    let mut conn = Connection::new(1);
    conn.disconnect(); // manual disconnect

    let conn2 = Connection::new(2);
    // conn2 ကို manual disconnect မလုပ်
    // drop မှာ auto-disconnect ဖြစ်မယ်
}
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - RAII Wrapper
```rust
// Socket wrapper ရေးပါ:
// - connect(), send(), receive() method တွေ
// - Drop မှာ auto-disconnect
// - drop order ကို စမ်းကြည့်ပါ
```

### လေ့ကျင့်ခန်း ၂ - ရေတွက်သော Drop
```rust
// GlobalDropCounter ရေးပါ:
// - static counter ဖြင့် drop ဖြစ်တဲ့ object ရေတွက်
// - Drop မှာ counter တိုး
// - စုစုပေါင်း ဘယ်နှစ်ခု drop ဖြစ်တယ် ပြပါ
```

### လေ့ကျင့်ခန်း ၃ - Scoped Guard
```rust
// MutexGuard လို pattern ရေးပါ:
// - lock ယူတဲ့အခါ guard ပြန်ပေး
// - guard drop ဖြစ်တဲ့အခါ lock ပြန်လွှတ်
// - RAII pattern ကို လေ့လာပါ
```

## အကျဉ်းချုပ်

- `Drop` trait က value တစ်ခု scope ကနေ ထွက်တဲ့အခါ run ဖြစ်ပါတယ်
- RAII pattern ရဲ့ အဓိက အစိတ်အပိုင်း ဖြစ်ပါတယ်
- Drop order က LIFO (နောက်ဖန်တီးတာ အရင် drop) ဖြစ်ပါတယ်
- `std::mem::drop()` ဖြင့် စောစော drop လုပ်နိုင်ပါတယ်
- Resource management (file, connection, lock) အတွက် အလွန် အသုံးဝင်ပါတယ်
