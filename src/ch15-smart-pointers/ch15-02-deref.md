# အခန်း ၁၅.၂ - Deref Trait

## Deref Trait ဆိုတာ ဘာလဲ?

`Deref` trait က smart pointer တွေကို ပုံမှန် reference လို သုံးနိုင်အောင် လုပ်ပေးပါတယ်။ `*` operator ကို customize လုပ်ပြီး deref coercion ကြောင့် smart pointer တွေကို function parameter တွေမှာ တိုက်ရိုက် သုံးနိုင်ပါတယ်။

## Deref Trait အခြေခံ

```rust
use std::ops::Deref;

// ကိုယ်ပိုင် smart pointer ဖန်တီးခြင်း
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

// Deref trait implement လုပ်ခြင်း
impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);

    // *y ဆိုတာ Rust က *(y.deref()) အဖြစ် ပြောင်းပေးတယ်
    assert_eq!(5, *y);
    println!("y value: {}", *y); // 5
}
```

## Deref Coercion

Deref coercion က type ပြောင်းလဲပေးတဲ့ rule ဖြစ်ပါတယ်။ `&T` ကို `&U` အဖြစ် အလိုအလျောက် ပြောင်းပေးပါတယ်။

```rust
// Deref coercion ဥပမာ
fn hello(name: &str) {
    println!("မင်္ဂလာပါ, {}!", name);
}

fn main() {
    let name = Box::new(String::from("Rust Myanmar"));

    // Deref coercion ကြောင့် အလိုအလျောက် ပြောင်းပေးတယ်
    // Box<String> -> &String -> &str
    hello(&name);

    // ကိုယ်တိုင် deref လုပ်ရင်
    hello(&(*name)[..]);
}
```

## Deref Coercion Rule များ

```rust
// Rule 1: &T -> &U (T: Deref<Target=U>)
// Box<String> -> &String -> &str

// Rule 2: &mut T -> &mut U (T: DerefMut<Target=U>)
// &mut Box<String> -> &mut String

// Rule 3: &mut T -> &U (T: Deref<Target=U>)
// &mut String -> &str (mutable ကို immutable ပြောင်း)
```

## ကိုယ်ပိုင် Smart Pointer ဖန်တီးခြင်း

```rust
use std::ops::Deref;

// ကိုယ်ပိုင် smart pointer - logging ပါဝင်တဲ့
struct LoggingBox<T> {
    data: T,
    name: String,
}

impl<T> LoggingBox<T> {
    fn new(data: T, name: &str) -> Self {
        println!("[{}] ဖန်တီးနေတယ်", name);
        LoggingBox {
            data,
            name: String::from(name),
        }
    }
}

impl<T> Deref for LoggingBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        println!("[{}] deref လုပ်နေတယ်", self.name);
        &self.data
    }
}

impl<T> Drop for LoggingBox<T> {
    fn drop(&mut self) {
        println!("[{}] ဖျက်နေတယ်", self.name);
    }
}

fn main() {
    let value = LoggingBox::new(42, "my_value");
    println!("Value: {}", *value); // deref ဖြစ်ပြီး logging ထွက်မယ်
}
```

## Deref နှင့် Collection

```rust
use std::ops::Deref;

// Vec ကို wrapper လုပ်ခြင်း
struct SortedVec<T: Ord> {
    data: Vec<T>,
}

impl<T: Ord> SortedVec<T> {
    fn new() -> Self {
        SortedVec { data: Vec::new() }
    }

    // ထည့်တိုင်း sort လုပ်ပေးတယ်
    fn insert(&mut self, item: T) {
        let pos = self.data.binary_search(&item).unwrap_or_else(|e| e);
        self.data.insert(pos, item);
    }
}

impl<T: Ord> Deref for SortedVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.data
    }
}

fn main() {
    let mut sv = SortedVec::new();
    sv.insert(5);
    sv.insert(2);
    sv.insert(8);
    sv.insert(1);
    sv.insert(3);

    // Deref ကြောင့် slice method တွေ သုံးနိုင်
    println!("Sorted: {:?}", &sv[..]); // [1, 2, 3, 5, 8]
    println!("Length: {}", sv.len());
    println!("First: {:?}", sv.first());
    println!("Contains 3: {}", sv.contains(&3));
}
```

## DerefMut Trait

```rust
use std::ops::{Deref, DerefMut};

// Mutable deref support
struct MutableWrapper<T> {
    data: Vec<T>,
}

impl<T> MutableWrapper<T> {
    fn new() -> Self {
        MutableWrapper { data: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.data.push(item);
    }
}

impl<T> Deref for MutableWrapper<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        &self.data
    }
}

impl<T> DerefMut for MutableWrapper<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        &mut self.data
    }
}

fn main() {
    let mut wrapper = MutableWrapper::new();
    wrapper.push(1);
    wrapper.push(2);
    wrapper.push(3);

    // DerefMut ကြောင့် mutable method တွေ သုံးနိုင်
    wrapper.sort();
    wrapper.reverse();

    println!("{:?}", wrapper); // [3, 2, 1]
}
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - ကိုယ်ပိုင် Smart Pointer
```rust
// CountedBox<T> ဆိုတဲ့ smart pointer ရေးပါ:
// - deref access ရေတွက်ပေးတဲ့ counter ပါဝင်
// - Deref trait implement လုပ်ပါ
// - access_count() method ဖြင့် ရေတွက်ချက် ပြန်ပေးပါ
```

### လေ့ကျင့်ခန်း ၂ - Deref Coercion
```rust
// အမျိုးမျိုးသော deref coercion ဥပမာတွေ စမ်းကြည့်ပါ:
// Box<String> -> &str
// Rc<Vec<i32>> -> &[i32]
// ဘယ်လို chain ဖြစ်တယ် လေ့လာပါ
```

### လေ့ကျင့်ခန်း ၃ - Wrapper Type
```rust
// Vec<T> ကို wrap လုပ်တဲ့ LimitedVec<T> ရေးပါ:
// - အများဆုံး element အရေအတွက် ကန့်သတ်ထား
// - Deref ဖြင့် slice method တွေ သုံးနိုင်
// - DerefMut ဖြင့် sort, reverse စသည် သုံးနိုင်
```

## အကျဉ်းချုပ်

- `Deref` trait က `*` operator ကို customize လုပ်ပေးပါတယ်
- Deref coercion က type ပြောင်းလဲပေးတဲ့ အလိုအလျောက် rule ဖြစ်ပါတယ်
- `Box<T>`, `Rc<T>`, `Vec<T>`, `String` တွေအားလုံး Deref implement ထားပါတယ်
- ကိုယ်ပိုင် smart pointer တွေ Deref trait ဖြင့် ဖန်တီးနိုင်ပါတယ်
- Deref coercion chain ရှိပြီး အဆင့်ဆင့် ပြောင်းပေးပါတယ်
