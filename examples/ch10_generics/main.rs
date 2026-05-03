// ============================================================
// အခန်း ၁၀ - Generics (ယေဘုယျအမျိုးအစားများ)
// generic functions, generic structs, generic enums
// ============================================================
// Generics ဖြင့် type အမျိုးမျိုးနဲ့ အလုပ်လုပ်တဲ့ code ရေးနိုင်

// ---- Generic Function ----
// T = type parameter (မည်သည့် type မဆို)
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in &list[1..] {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// generic function with multiple type params
fn pair<A, B>(first: A, second: B) -> (A, B) {
    (first, second)
}

// ---- Generic Struct ----
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// different types for x and y
#[derive(Debug)]
struct MixedPoint<T, U> {
    x: T,
    y: U,
}

// generic struct with methods
impl<T> Point<T> {
    fn new(x: T, y: T) -> Point<T> {
        Point { x, y }
    }
}

// method only for Point<f64>
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// generic method
impl<T: std::fmt::Display + Copy> Point<T> {
    fn display(&self) {
        println!("  ({}, {})", self.x, self.y);
    }
}

// ---- Generic Enum ----
// Option<T> နဲ့ Result<T,E> ကိုယ်တိုင် generic enum များဖြစ်
#[derive(Debug)]
enum Storage<T> {
    Value(T),
    Empty,
}

#[derive(Debug)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

// ---- Generic with trait bounds ----
fn print_all<T: std::fmt::Debug>(items: &[T]) {
    for item in items {
        print!("{:?} ", item);
    }
    println!();
}

fn main() {
    // ---- Generic Function ----
    println!("--- Generic Functions ---");
    let numbers = vec![34, 50, 25, 100, 65];
    println!("largest number = {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("largest char = {}", largest(&chars));

    let floats = vec![1.5, 3.7, 2.1, 4.9];
    println!("largest float = {}", largest(&floats));

    let p = pair("Rust", 42);
    println!("pair: {:?}", p);

    // ---- Generic Struct ----
    println!("\n--- Generic Structs ---");
    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.0 };
    println!("integer point: {:?}", integer_point);
    println!("float point: {:?}", float_point);

    // mixed types
    let mixed = MixedPoint { x: 5, y: 4.0 };
    println!("mixed point: {:?}", mixed);

    // constructor
    let p2 = Point::new(3, 7);
    println!("new point: {:?}", p2);

    // f64-specific method
    let fp = Point::new(3.0, 4.0);
    println!("distance from origin = {:.2}", fp.distance_from_origin());

    // generic method
    println!("display:");
    integer_point.display();
    float_point.display();

    // ---- Generic Enum ----
    println!("\n--- Generic Enums ---");
    let val: Storage<i32> = Storage::Value(42);
    let empty: Storage<String> = Storage::Empty;
    println!("storage: {:?}, {:?}", val, empty);

    let left: Either<i32, String> = Either::Left(100);
    let right: Either<i32, String> = Either::Right(String::from("hello"));
    println!("left: {:?}, right: {:?}", left, right);

    // match generic enum
    match val {
        Storage::Value(v) => println!("value: {}", v),
        Storage::Empty => println!("empty"),
    }

    // ---- print_all ----
    println!("\n--- Trait Bound Generics ---");
    print_all(&[1, 2, 3, 4, 5]);
    print_all(&["a", "b", "c"]);
    print_all(&[true, false, true]);

    // ---- Generic with Option ----
    println!("\n--- Generic Option ---");
    fn first_element<T>(slice: &[T]) -> Option<&T> {
        if slice.is_empty() {
            None
        } else {
            Some(&slice[0])
        }
    }

    println!("first of [1,2,3]: {:?}", first_element(&[1, 2, 3]));
    let empty: &[i32] = &[];
    println!("first of []: {:?}", first_element(empty));
}
