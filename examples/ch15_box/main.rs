// အခန်း ၁၅: Box<T> - Smart Pointer
// Heap ပေါ်မှာ data ထားခြင်း

// Recursive type အတွက် Box လိုအပ်ပါတယ်
// Box က heap ပေါ်မှာ data ထားပြီး stack ပေါ်မှာ pointer ထားပါတယ်

// Cons list - recursive type
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    // ===== Basic Box usage =====
    let b = Box::new(5);
    println!("b = {}", b); // automatic dereference

    // ===== Recursive type with Box =====
    use List::{Cons, Nil};

    // Box မပါရင် compiler က size ကို မသိနိုင်ပါဘူး
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));

    // list ကို ဖတ်ပါ
    fn print_list(list: &List) {
        match list {
            Cons(value, next) => {
                print!("{} -> ", value);
                print_list(next);
            }
            List::Nil => println!("Nil"),
        }
    }

    print_list(&list);

    // ===== Box သုံးပုံ =====

    // 1. Large data - stack မှာ နေရာမယူအောင်
    let large_array = Box::new([0u8; 1024 * 1024]); // 1MB heap ပေါ်မှာ
    println!("array size: {}", large_array.len());

    // 2. Trait objects - polymorphism
    trait Animal {
        fn speak(&self) -> &str;
    }

    struct Dog;
    struct Cat;

    impl Animal for Dog {
        fn speak(&self) -> &str { "ဟောင်!" }
    }

    impl Animal for Cat {
        fn speak(&self) -> &str { "မြည်!" }
    }

    // Box<dyn Animal> က different types တွေကို same collection ထဲ ထားနိုင်ပါတယ်
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog),
        Box::new(Cat),
        Box::new(Dog),
    ];

    for animal in animals.iter() {
        println!("Animal says: {}", animal.speak());
    }

    // 3. Ownership transfer
    let x = 5;
    let y = Box::new(x); // x ကို heap ပေါ် copy လုပ်ပါတယ်
    println!("x = {}, y = {}", x, y); // x ကို သုံးနိုင်ဆဲ (Copy type)

    // Heap memory က scope ပြီးရင် automatically drop ဖြစ်ပါတယ်
    println!("Box က Drop trait implement လုပ်ထားပါတယ်");
}
