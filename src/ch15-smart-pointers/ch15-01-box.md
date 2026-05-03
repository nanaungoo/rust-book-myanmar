# အခန်း ၁၅.၁ - Box<T>

## Box<T> ဆိုတာ ဘာလဲ?

`Box<T>` က data ကို **heap** ပေါ်မှာ သိမ်းဆည်းပေးတဲ့ စမတ်ပွိုင့် ဖြစ်ပါတယ်။ Stack ပေါ်မှာ pointer တစ်ခုပဲ ရှိပြီး data က heap ပေါ်မှာ ရှိပါတယ်။

## Box<T> ဘယ်အခါ သုံးမလဲ?

1. **Compile-time size မသိတဲ့ type** - recursive type တွေ
2. **ကြီးမားတဲ့ data** - stack ပေါ် မထားချင်တာ
3. **Ownership လွှဲပြောင်းခြင်း** - trait object တွေ

## အခြေခံ သုံးစွဲပုံ

```rust
// Box<T> အခြေခံ သုံးစွဲပုံ
fn main() {
    // heap ပေါ်မှာ i32 တန်ဖိုး သိမ်းဆည်းခြင်း
    let boxed_number = Box::new(42);
    println!("Box value: {}", *boxed_number); // dereference ဖြင့် ယူ

    // Box ကို stack ပေါ်မှာ move လုပ်နိုင်
    let another_box = boxed_number;
    println!("Another: {}", *another_box);
    // println!("{}", *boxed_number); // Error! move ဖြစ်ပြီ
}
```

## Recursive Type - Box ရဲ့ အဓိက အသုံးဝင်ပုံ

Recursive type ဆိုတာ ကိုယ့်ကိုယ်ကို ကိုးကားတဲ့ type ဖြစ်ပါတယ်။ Box မပါဘဲ recursive type ဖန်တီးလို့ မရပါဘူး။

```rust
// Recursive type - Linked List
enum List {
    Cons(i32, Box<List>), // Box သုံးထားလို့ size သိပါတယ်
    Nil,
}

use List::{Cons, Nil};

fn main() {
    // Linked list ဖန်တီးခြင်း: 1 -> 2 -> 3 -> Nil
    let list = Cons(1,
        Box::new(Cons(2,
            Box::new(Cons(3,
                Box::new(Nil))))));

    // list ကို ဖတ်ခြင်း
    print_list(&list);
}

fn print_list(list: &List) {
    match list {
        Cons(value, next) => {
            print!("{} -> ", value);
            print_list(next);
        }
        Nil => println!("Nil"),
    }
}
// Output: 1 -> 2 -> 3 -> Nil
```

## Box မပါဘဲ Recursive Type ကြိုးစားကြည့်ခြင်း

```rust
// Box မပါဘဲ recursive type - compile error ဖြစ်မယ်
enum BadList {
    Cons(i32, BadList), // Error! infinite size
    Nil,
}

// Rust က "recursive type has infinite size" ဆိုတဲ့ error ပေးမယ်
// Box သုံးပြီး indirection ထည့်မှ size ကို သိနိုင်မယ်
```

## Tree Data Structure

```rust
// Binary Tree ဖန်တီးခြင်း
#[derive(Debug)]
enum Tree {
    Node {
        value: i32,
        left: Box<Tree>,
        right: Box<Tree>,
    },
    Empty,
}

impl Tree {
    // node အသစ် ဖန်တီးခြင်း
    fn new(value: i32) -> Tree {
        Tree::Node {
            value,
            left: Box::new(Tree::Empty),
            right: Box::new(Tree::Empty),
        }
    }

    // ဘယ်ဘက် node ထည့်ခြင်း
    fn with_left(mut self, left: Tree) -> Tree {
        if let Tree::Node { ref mut left: l, .. } = self {
            *l = Box::new(left);
        }
        self
    }

    // ညာဘက် node ထည့်ခြင်း
    fn with_right(mut self, right: Tree) -> Tree {
        if let Tree::Node { ref mut right: r, .. } = self {
            *r = Box::new(right);
        }
        self
    }

    // tree ရဲ့ အမြင့် တွက်ချက်ခြင်း
    fn height(&self) -> usize {
        match self {
            Tree::Node { left, right, .. } => {
                1 + std::cmp::max(left.height(), right.height())
            }
            Tree::Empty => 0,
        }
    }
}

fn main() {
    //       1
    //      / \
    //     2   3
    //    /
    //   4
    let tree = Tree::new(1)
        .with_left(
            Tree::new(2)
                .with_left(Tree::new(4))
        )
        .with_right(Tree::new(3));

    println!("Tree: {:?}", tree);
    println!("အမြင့်: {}", tree.height()); // 3
}
```

## Trait Object အဖြစ် Box သုံးခြင်း

```rust
// trait object အဖြစ် Box သုံးခြင်း
trait Animal {
    fn speak(&self) -> String;
    fn name(&self) -> &str;
}

struct Dog { name: String }
struct Cat { name: String }

impl Animal for Dog {
    fn speak(&self) -> String {
        format!("{}: ဟောင်!", self.name)
    }
    fn name(&self) -> &str { &self.name }
}

impl Animal for Cat {
    fn speak(&self) -> String {
        format!("{}: မောင်း!", self.name)
    }
    fn name(&self) -> &str { &self.name }
}

fn main() {
    // trait object vector
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog { name: String::from("ဗုံး") }),
        Box::new(Cat { name: String::from("ကြောင်") }),
        Box::new(Dog { name: String::from("ဘောလုံး") }),
    ];

    for animal in &animals {
        println!("{}", animal.speak());
    }
}
```

## Box နှင့် Function Return

```rust
// ကြီးမားတဲ့ struct ကို Box ဖြင့် return လုပ်ခြင်း
#[derive(Debug)]
struct LargeData {
    buffer: [u8; 1024 * 1024], // 1MB buffer
}

fn create_large_data() -> Box<LargeData> {
    Box::new(LargeData {
        buffer: [0; 1024 * 1024],
    })
}

fn main() {
    let data = create_large_data(); // stack move မဟုတ်
    println!("Data size: {} bytes", std::mem::size_of_val(&*data));
}
```

## Box ကို Deref လုပ်ခြင်း

```rust
// Box က Deref trait implement ထားလို့
// ပုံမှန် reference လို သုံးနိုင်
fn greet(name: &str) {
    println!("မင်္ဂလာပါ, {}!", name);
}

fn main() {
    let name = Box::new(String::from("Rust Myanmar"));

    // Box<String> ကို &String လို သုံးနိုင်
    greet(&name); // auto-deref

    // String ကို &str လို သုံးနိုင် (deref coercion)
    println!("Name: {}", name);
}
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - Linked List ရေးခြင်း
```rust
// Box သုံးပြီး singly linked list ရေးပါ:
// - push_front(value) - ရှေ့မှာ ထည့်
// - pop_front() -> Option<i32> - ရှေ့က ဖယ်
// - display() - list ကို print
```

### လေ့ကျင့်ခန်း ၂ - Expression Tree
```rust
// Box သုံးပြီး expression tree ရေးပါ:
// enum Expr { Add(Box<Expr>, Box<Expr>), Mul(Box<Expr>, Box<Expr>), Num(f64) }
// evaluate() method ရေးပြီး တန်ဖိုး တွက်ထုတ်ပါ
```

### လေ့ကျင့်ခန်း ၃ - Trait Object
```rust
// Shape trait ဖန်တီးပြီး Circle, Rectangle ရေးပါ
// Vec<Box<dyn Shape>> ထဲမှာ ထည့်ပြီး
// area() နှင့် perimeter() တွက်ချက်ပါ
```

## အကျဉ်းချုပ်

- `Box<T>` က data ကို heap ပေါ်မှာ သိမ်းဆည်းပေးပါတယ်
- Recursive type တွေအတွက် Box က မရှိမဖြစ် လိုအပ်ပါတယ်
- Trait object အဖြစ် `Box<dyn Trait>` သုံးနိုင်ပါတယ်
- Deref coercion ကြောင့် Box ကို reference လို သုံးနိုင်ပါတယ်
- ကြီးမားတဲ့ data တွေကို stack ပေါ် move လုပ်တာထက် Box သုံးတာ ပိုကောင်းပါတယ်
