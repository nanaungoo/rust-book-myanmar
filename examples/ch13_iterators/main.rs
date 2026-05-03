// အခန်း ၁၃: Iterators - ထပ်ကိန်း
// Rust ရဲ့ Iterator trait နှင့် adapter methods များ

fn main() {
    // ===== Iterator trait =====
    let numbers = vec![1, 2, 3, 4, 5];

    // iter() က immutable reference ပေးပါတယ်
    for n in numbers.iter() {
        println!("Number: {}", n);
    }

    // into_iter() က ownership ယူပါတယ်
    let names = vec![String::from("မောင်"), String::from("မြတ်")];
    for name in names.into_iter() {
        println!("Name: {}", name); // names ကို ဒီနောက် သုံးလို့မရတော့ပါ
    }

    // iter_mut() က mutable reference ပေးပါတယ်
    let mut scores = vec![80, 90, 70];
    for score in scores.iter_mut() {
        *score += 5; // အမှတ်တိုးပါ
    }
    println!("Updated: {:?}", scores);

    // ===== next() method =====
    let mut iter = vec![10, 20, 30].into_iter();
    println!("next: {:?}", iter.next()); // Some(10)
    println!("next: {:?}", iter.next()); // Some(20)
    println!("next: {:?}", iter.next()); // Some(30)
    println!("next: {:?}", iter.next()); // None

    // ===== Adapter methods =====

    // map - ပြောင်းလဲခြင်း
    let doubled: Vec<i32> = vec![1, 2, 3].iter().map(|x| x * 2).collect();
    println!("doubled: {:?}", doubled); // [2, 4, 6]

    // filter - စစ်ထုတ်ခြင်း
    let evens: Vec<&i32> = vec![1, 2, 3, 4, 5, 6].iter().filter(|&&x| x % 2 == 0).collect();
    println!("evens: {:?}", evens); // [2, 4, 6]

    // sum - စုစုပေါင်း
    let total: i32 = vec![1, 2, 3, 4, 5].iter().sum();
    println!("sum: {}", total); // 15

    // chain - ပေါင်းခြင်း
    let a = vec![1, 2];
    let b = vec![3, 4];
    let chained: Vec<&i32> = a.iter().chain(b.iter()).collect();
    println!("chained: {:?}", chained);

    // enumerate - index ထည့်ခြင်း
    for (i, val) in vec!["الف", "ب", "ت"].iter().enumerate() {
        println!("{}: {}", i, val);
    }

    // zip - တွဲခြင်း
    let names = vec!["မောင်", "မြတ်"];
    let ages = vec![25, 30];
    let people: Vec<_> = names.iter().zip(ages.iter()).collect();
    println!("people: {:?}", people);

    // take နှင့် skip
    let first_two: Vec<&i32> = vec![1, 2, 3, 4, 5].iter().take(2).collect();
    println!("first two: {:?}", first_two);

    let skip_two: Vec<&i32> = vec![1, 2, 3, 4, 5].iter().skip(2).collect();
    println!("skip two: {:?}", skip_two);

    // any နှင့် all
    let nums = vec![2, 4, 6, 8];
    let all_even = nums.iter().all(|&x| x % 2 == 0);
    println!("all even: {}", all_even); // true

    let has_five = nums.iter().any(|&x| x == 5);
    println!("has five: {}", has_five); // false

    // fold - accumulator
    let sum = vec![1, 2, 3, 4].iter().fold(0, |acc, x| acc + x);
    println!("fold sum: {}", sum); // 10

    // find - ရှာခြင်း
    let first_even = vec![1, 3, 4, 7, 8].iter().find(|&&x| x % 2 == 0);
    println!("first even: {:?}", first_even); // Some(4)

    // count
    let count = vec![1, 2, 3, 4, 5].iter().filter(|&&x| x > 3).count();
    println!("count > 3: {}", count); // 2

    // ===== Custom iterator =====
    struct Counter {
        count: u32,
        max: u32,
    }

    impl Counter {
        fn new(max: u32) -> Counter {
            Counter { count: 0, max }
        }
    }

    impl Iterator for Counter {
        type Item = u32;

        fn next(&mut self) -> Option<Self::Item> {
            if self.count < self.max {
                self.count += 1;
                Some(self.count)
            } else {
                None
            }
        }
    }

    let counter = Counter::new(5);
    let result: Vec<u32> = counter.collect();
    println!("counter: {:?}", result); // [1, 2, 3, 4, 5]

    // iterator chaining
    let sum: u32 = Counter::new(5)
        .zip(Counter::new(5).skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("chained sum: {}", sum);
}
