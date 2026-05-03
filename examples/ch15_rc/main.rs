// အခန်း ၁၅: Rc<T> - Reference Counting
// Ownership အမျိုးမျိုးခွဲဝေပိုင်ဆိုင်ခြင်း

use std::rc::Rc;

fn main() {
    // ===== Rc<T> basics =====
    // Rc က reference count ဖြင့် ownership ကို track လုပ်ပါတယ်
    // single-threaded မှာပဲ သုံးနိုင်ပါတယ်

    let a = Rc::new(String::from("ဒေတာ"));
    println!("a created, count = {}", Rc::strong_count(&a)); // 1

    // Rc::clone() က data ကို deep copy မလုပ်ပါဘူး
    // reference count ကိုပဲ တိုးပေးပါတယ်
    let b = Rc::clone(&a);
    println!("b cloned, count = {}", Rc::strong_count(&a)); // 2

    {
        let c = Rc::clone(&a);
        println!("c cloned, count = {}", Rc::strong_count(&a)); // 3
        println!("c = {}", c);
    } // c ထွက်သွားပြီ, count ကျပါတယ်

    println!("after scope, count = {}", Rc::strong_count(&a)); // 2

    // ===== Cons List with Rc =====
    enum List {
        Cons(i32, Rc<List>),
        Nil,
    }

    use List::{Cons, Nil};

    // shared ownership - multiple lists က shared tail ကို ညွှန်နိုင်ပါတယ်
    let shared = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));

    let list1 = Cons(1, Rc::clone(&shared));
    let list2 = Cons(2, Rc::clone(&shared));

    println!("shared ref count = {}", Rc::strong_count(&shared)); // 3

    // ===== Rc ကို iterate လုပ်ခြင်း =====
    fn print_list(list: &List) {
        match list {
            Cons(val, next) => {
                print!("{} -> ", val);
                print_list(next);
            }
            List::Nil => println!("Nil"),
        }
    }

    print!("list1: "); print_list(&list1);
    print!("list2: "); print_list(&list2);

    // ===== Weak references =====
    // Rc::downgrade() က weak reference ပေးပါတယ်
    // weak count က strong count ကို မထိခိုက်ပါဘူး
    let strong = Rc::new(String::from("strong data"));
    let weak = Rc::downgrade(&strong);

    println!("strong count = {}", Rc::strong_count(&strong)); // 1

    // weak reference က upgrade လုပ်ရပါမယ်
    match weak.upgrade() {
        Some(data) => println!("weak upgraded: {}", data),
        None => println!("data ပျောက်သွားပြီ"),
    }

    drop(strong); // strong reference ကို drop လုပ်ပါ

    match weak.upgrade() {
        Some(data) => println!("weak upgraded: {}", data),
        None => println!("data ပျောက်သွားပြီ"), // ဒါ print ဖြစ်ပါမယ်
    }
}
