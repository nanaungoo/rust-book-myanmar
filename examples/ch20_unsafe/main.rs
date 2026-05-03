// အခန်း ၂၀: unsafe Rust
// Raw pointers, unsafe functions, extern

use std::slice;

fn main() {
    // ===== Raw pointers =====
    let mut num = 5;

    // raw pointer ဖန်တီးခြင်း - safe
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    // raw pointer dereference - unsafe block လိုအပ်ပါတယ်
    unsafe {
        println!("r1 = {}", *r1);
        println!("r2 = {}", *r2);
        *r2 = 10;
        println!("r2 (modified) = {}", *r2);
    }

    // ===== Calling unsafe functions =====
    unsafe {
        dangerous();
    }

    // ===== Safe abstraction over unsafe code =====
    let mut data = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut(&mut data, 3);
    println!("left: {:?}", left);
    println!("right: {:?}", right);

    // ===== extern - C function calls =====
    // C standard library abs() function ကို ခေါ်ခြင်း
    extern "C" {
        fn abs(input: i32) -> i32;
    }

    unsafe {
        println!("abs(-3) = {}", abs(-3));
        println!("abs(5) = {}", abs(5));
    }

    // ===== Accessing mutable static variable =====
    // static variable ကို read/write လုပ်ခြင်း unsafe ဖြစ်ပါတယ်
    static mut COUNTER: u32 = 0;

    unsafe {
        COUNTER += 1;
        println!("COUNTER = {}", COUNTER);
    }

    // ===== Implementing unsafe trait =====
    // unsafe trait ဆိုတာ implementer က safety guarantee ပေးရတဲ့ trait ပါ
    unsafe trait Foo {
        fn method(&self) -> i32;
    }

    struct Bar;

    unsafe impl Foo for Bar {
        fn method(&self) -> i32 {
            42
        }
    }

    let b = Bar;
    println!("Foo::method() = {}", b.method());

    // ===== Union (advanced) =====
    #[repr(C)]
    union MyUnion {
        i: i32,
        f: f32,
    }

    let u = MyUnion { i: 42 };
    unsafe {
        println!("union as int: {}", u.i);
        println!("union as float: {}", u.f); // bit reinterpretation
    }

    println!("unsafe Rust ပြီးပြီ!");
}

// unsafe function သတ်မှတ်ခြင်း
unsafe fn dangerous() {
    println!("ဒါက unsafe function ပါ!");
}

// safe wrapper around unsafe code
fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();

    assert!(mid <= len, "mid က len ထက်ကြီးလို့မရပါ");

    // unsafe block ထဲမှာ raw pointer တွေသုံးပါတယ်
    // ဒါပေမယ့် safe interface ပေးပါတယ်
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
