# အခန်း ၂၀: အဆင့်မြင့် အကြောင်းအရာများ (Advanced Topics)

ဒီအခန်းမှာ Rust ရဲ့ အဆင့်မြင့် features တွေကို လေ့လာပါမည်။

## unsafe Rust

```rust
fn main() {
    // raw pointer ဖန်တီးခြင်း
    let mut num = 5;
    let r1 = &num as *const i32;    // immutable raw pointer
    let r2 = &mut num as *mut i32;  // mutable raw pointer

    // unsafe block ထဲမှာပဲ raw pointer dereference လုပ်နိုင်ပါတယ်
    unsafe {
        println!("r1 = {}", *r1);
        println!("r2 = {}", *r2);
        *r2 = 10;
        println!("r2 = {}", *r2);
    }
}

// unsafe function
unsafe fn dangerous() {
    println!("unsafe function");
}

// safe wrapper around unsafe code
fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();

    assert!(mid <= len);

    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

## extern ဖြင့် C Function ခေါ်ခြင်း

```rust
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    unsafe {
        println!("|-3| = {}", abs(-3));
    }
}
```

## Macro များ

```rust
// declarative macro
macro_rules! my_vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}

fn main() {
    let v = my_vec![1, 2, 3];
    println!("{:?}", v);
}
```

## Advanced Traits

```rust
// associated types
trait Iterator {
    type Item; // associated type
    fn next(&mut self) -> Option<Self::Item>;
}

// fully qualified syntax
trait Animal {
    fn name(&self) -> String;
}

struct Dog;
impl Animal for Dog {
    fn name(&self) -> String {
        String::from("ခွေး")
    }
}

// operator overloading
use std::ops::Add;

#[derive(Debug, Copy, Clone)]
struct Point {
    x: f64,
    y: f64,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
```

## Advanced Types

```rust
// type alias
type Kilometers = i32;
type Thunk = Box<dyn Fn() + Send + 'static>;

// never type
fn bar() -> ! {
    panic!("ဘယ်တော့မှ return မလုပ်ပါဘူး");
}

// dynamically sized types
fn generic<T: ?Sized>(t: &T) {
    // T က DST ဖြစ်နိုင်ပါတယ်
}
```

## Function Pointers

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn main() {
    let result = apply(add_one, 5);
    println!("ရလဒ်: {}", result);
}
```

## လေ့ကျင့်ခန်း

1. `unsafe` block ထဲမှာ raw pointer သုံးပါ
2. `macro_rules!` ဖြင့် custom macro ရေးပါ
3. `Add` trait ကို custom struct မှာ implement လုပ်ပါ
