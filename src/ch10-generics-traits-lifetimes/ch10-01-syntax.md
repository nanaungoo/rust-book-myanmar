# ယေဘုယျ ကုဒ်ရေးခြင်း (Generic Syntax)

**ယေဘုယျ (Generics)** ဆိုတာ type ကို ကြိုတင်သတ်မှတ်မထားဘဲ code ရေးနိုင်တဲ့ စွမ်းရည်ပါ။ ဒါကြောင့် function တစ်ခုတည်းနဲ့ different types တွေကို handle လုပ်နိုင်ပါတယ်။

## Function တွင် Generics

```rust
// T က generic type parameter ဖြစ်ပါတယ်
// T: PartialOrd ဆိုတာ T type ကို compare လုပ်နိုင်ရမယ်လို့ ဆိုလိုပါတယ်
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    // ကိန်းဂဏန်းများ
    let numbers = vec![34, 50, 25, 100, 65];
    println!("အကြီးဆုံးကိန်း = {}", largest(&numbers));

    // စာလုံးများ
    let chars = vec!['y', 'm', 'a', 'q'];
    println!("အကြီးဆုံးစာလုံး = {}", largest(&chars));
}
```

## Struct တွင် Generics

```rust
// Point<T> က T type သုံးတဲ့ generic struct ဖြစ်ပါတယ်
struct Point<T> {
    x: T,
    y: T,
}

// different types သုံးချင်ရင် T, U လိုမျိုး သတ်မှတ်နိုင်ပါတယ်
struct MixedPoint<T, U> {
    x: T,
    y: U,
}

fn main() {
    // integer point
    let integer_point = Point { x: 5, y: 10 };
    // float point
    let float_point = Point { x: 1.0, y: 4.0 };

    // mixed types
    let mixed = MixedPoint { x: 5, y: 4.0 };

    println!("integer: ({}, {})", integer_point.x, integer_point.y);
    println!("float: ({}, {})", float_point.x, float_point.y);
    println!("mixed: ({}, {})", mixed.x, mixed.y);
}
```

## Enum တွင် Generics

Rust ၏ built-in enums တွေက generics သုံးပါတယ်:

```rust
// Option<T> က T type ကို hold လုပ်နိုင်ပါတယ်
enum Option<T> {
    Some(T),
    None,
}

// Result<T, E> က success (T) သို့ error (E) ကို represent လုပ်ပါတယ်
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

## Method များတွင် Generics

```rust
struct Point<T> {
    x: T,
    y: T,
}

// impl<T> ဆိုတာ T type အတွက် method ကြေညာခြင်း ဖြစ်ပါတယ်
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// တချို့ method တွေကို specific type အတွက်ပဲ ရေးနိုင်ပါတယ်
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let p = Point { x: 5, y: 10 };
    println!("x = {}", p.x());

    let float_point = Point { x: 3.0, y: 4.0 };
    println!("distance = {}", float_point.distance_from_origin());
}
```

## Performance

Rust က generics တွေကို **monomorphization** လုပ်ပါတယ်။ ဒါက compile time မှာ specific type တွေအတွက် code ကို generate လုပ်ပေးတာဖြစ်ပြီး runtime cost မရှိပါဘူး။

## လေ့ကျင့်ခန်း

1. `Point<T>` struct ကို `x()` နှင့် `y()` method နှစ်ခုပါအောင် ရေးပါ
2. generic `Stack<T>` struct ကို `push`, `pop`, `is_empty` method များဖြင့် ရေးပါ
3. `Wrapper<T>` struct ထဲမှာ value တစ်ခုထည့်ပြီး `display` method ရေးပါ
