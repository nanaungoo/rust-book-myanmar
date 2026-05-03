# အခန်း ၁၅ - စမတ်ပွိုင့် (Smart Pointers)

## စမတ်ပွိုင့် ဆိုတာ ဘာလဲ?

စမတ်ပွိုင့် (Smart Pointer) ဆိုတာ data ကို ရည်ညွှန်း (point) လုပ်ပြီး metadata နှင့် capability အပိုတွေ ပါဝင်တဲ့ data structure တစ်ခု ဖြစ်ပါတယ်။ Reference (`&`) နဲ့ မတူတဲ့အချက်က စမတ်ပွိုင့်တွေက data ရဲ့ ownership ကို ပိုင်ဆိုင်ပါတယ်။

## Rust မှာ အသုံးများတဲ့ စမတ်ပွိုင့်များ

| စမတ်ပွိုင့် | ရည်ရွယ်ချက် |
|------------|-------------|
| `Box<T>` | Heap ပေါ်မှာ data သိမ်းဆည်းခြင်း |
| `Rc<T>` | Reference counting - ownership မျှဝေခြင်း |
| `RefCell<T>` | Interior mutability - runtime borrow checking |

## Box<T> - Heap Allocation

```rust
// Box<T> - heap ပေါ်မှာ data သိမ်းဆည်းခြင်း
let boxed_number = Box::new(42);
println!("Box value: {}", *boxed_number); // 42

// Recursive type အတွက် Box သုံးခြင်း
enum List {
    Cons(i32, Box<List>), // Box မပါဘဲ recursive type မရ
    Nil,
}

use List::{Cons, Nil};
let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
```

## Rc<T> - Reference Counting

```rust
use std::rc::Rc;

// Rc<T> - ownership မျှဝေခြင်း
let shared_data = Rc::new(String::from("မျှဝေသုံး data"));

// Rc::clone က reference count တိုးပေးတယ် (deep copy မဟုတ်)
let clone1 = Rc::clone(&shared_data);
let clone2 = Rc::clone(&shared_data);

println!("Reference count: {}", Rc::strong_count(&shared_data)); // 3
println!("Data: {}", clone1);
```

## RefCell<T> - Interior Mutability

```rust
use std::cell::RefCell;

// RefCell<T> - immutable reference ရှိနေချိန်မှာ ပြင်ဆင်ခြင်း
let data = RefCell::new(vec![1, 2, 3]);

// borrow_mut() ဖြင့် mutable access
data.borrow_mut().push(4);
data.borrow_mut().push(5);

// borrow() ဖြင့် immutable access
println!("{:?}", data.borrow()); // [1, 2, 3, 4, 5]
```

## ဤအခန်းတွင် လေ့လာရမည့်အရာများ

- **Box<T>** - Heap allocation နှင့် recursive types
- **Deref trait** - Custom smart pointer behavior
- **Drop trait** - Cleanup logic

## နောက်အခန်း

- [ch15-01-box.md](ch15-01-box.md) - Box<T> အသေးစိတ်
- [ch15-02-deref.md](ch15-02-deref.md) - Deref trait
- [ch15-03-drop.md](ch15-03-drop.md) - Drop trait
