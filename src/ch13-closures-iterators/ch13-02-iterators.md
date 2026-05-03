# အခန်း ၁၃.၂ - ထပ်ကိန်း (Iterators)

## ထပ်ကိန်း (Iterator) ဆိုတာ ဘာလဲ?

ထပ်ကိန်း (Iterator) ဆိုတာ element စုစည်းမှု (collection) ထဲက item တွေကို တစ်ခုချင်းစီ စီစစ်ပေးတဲ့ **design pattern** တစ်ခု ဖြစ်ပါတယ်။ Rust မှာ `Iterator` trait က ဒီ pattern ကို implement လုပ်ပေးပါတယ်။

```rust
// Iterator trait ရဲ့ အဓိက method
pub trait Iterator {
    type Item; // ထပ်ကိန်းက ပြန်ပေးမယ့် item type
    fn next(&mut self) -> Option<Self::Item>; // နောက် item ကို ပြန်ပေး
}
```

## Iterator ဖန်တီးခြင်း

```rust
// Vec ကနေ iterator ဖန်တီးခြင်း
let numbers = vec![10, 20, 30];

// iter() method က &T (immutable reference) ပြန်ပေး
let mut iter = numbers.iter();

println!("{:?}", iter.next()); // Some(&10)
println!("{:?}", iter.next()); // Some(&20)
println!("{:?}", iter.next()); // Some(&30)
println!("{:?}", iter.next()); // None (ပြီးသွားပြီ)
```

## Iterator ဖန်တီးပုံ သုံးမျိုး

```rust
let mut names = vec![
    String::from("မောင်"),
    String::from("မြင့်"),
    String::from("သိန်း"),
];

// 1. iter() - &T (immutable reference) ပြန်ပေး
for name in names.iter() {
    println!("iter: {}", name);
}

// 2. iter_mut() - &mut T (mutable reference) ပြန်ပေး
for name in names.iter_mut() {
    name.push_str(" (ကျောင်းသား)"); // ပြင်ဆင်နိုင်
}

// 3. into_iter() - T (ownership) ပြန်ပေး
for name in names.into_iter() {
    println!("into_iter: {}", name); // ownership ယူထား
}
// names ကို ထပ်သုံးမရတော့
```

## ထပ်ကိန်း Adapter များ (Iterator Adapters)

Adapter တွေက iterator ကို ပြောင်းလဲပေးပါတယ်။ **Lazy** ဖြစ်တဲ့အတွက် terminal operation ခေါ်မှ အလုပ်လုပ်ပါတယ်။

### map - ပြောင်းလဲခြင်း

```rust
// map - item တစ်ခုချင်းစီကို ပြောင်းလဲပေးခြင်း
let numbers = vec![1, 2, 3, 4, 5];

let squared: Vec<i32> = numbers.iter()
    .map(|x| x * x) // တစ်ခုချင်းစီကို ပြန်စ (square) လုပ်
    .collect();

println!("{:?}", squared); // [1, 4, 9, 16, 25]
```

### filter - စီစစ်ခြင်း

```rust
// filter - condition နဲ့ ကိုက်ညီတာတွေ ရွေးချယ်ခြင်း
let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

let even_numbers: Vec<&i32> = numbers.iter()
    .filter(|x| *x % 2 == 0) // စုံဂဏန်းတွေ ရွေး
    .collect();

println!("{:?}", even_numbers); // [2, 4, 6, 8, 10]
```

### filter_map - စီစစ်ပြီး ပြောင်းလဲခြင်း

```rust
// filter_map - filter နှင့် map ပေါင်းစပ်ခြင်း
let strings = vec!["1", "two", "3", "four", "5"];

let numbers: Vec<i32> = strings.iter()
    .filter_map(|s| s.parse().ok()) // parse ဖြစ်တာတွေ ယူ
    .collect();

println!("{:?}", numbers); // [1, 3, 5]
```

### flat_map - ပြန့်ကားပြီး ပြောင်းလဲခြင်း

```rust
// flat_map - nested collection ကို ပြန့်ကားပြီး ပြောင်းလဲခြင်း
let sentences = vec!["hello world", "rust is great"];

let words: Vec<&str> = sentences.iter()
    .flat_map(|s| s.split_whitespace()) // စာလုံးတွေ ခွဲထုတ်
    .collect();

println!("{:?}", words); // ["hello", "world", "rust", "is", "great"]
```

### enumerate - အမှတ်စဉ်တပ်ခြင်း

```rust
// enumerate - index နှင့် item ပါတွဲပေးခြင်း
let fruits = vec!["သစ်သီး", "ပန်းသီး", "ငှက်ပျော"];

for (index, fruit) in fruits.iter().enumerate() {
    println!("{}. {}", index + 1, fruit);
}
// 1. သစ်သီး
// 2. ပန်းသီး
// 3. ငှက်ပျော
```

### zip - ပေါင်းစည်းခြင်း

```rust
// zip - iterator နှစ်ခုကို ပေါင်းစည်းခြင်း
let names = vec!["မောင်", "မြင့်", "သိန်း"];
let scores = vec![85, 92, 78];

let results: Vec<(&str, &i32)> = names.iter()
    .copied()
    .zip(scores.iter())
    .collect();

println!("{:?}", results);
// [("မောင်", 85), ("မြင့်", 92), ("သိန်း", 78)]
```

### take နှင့် skip

```rust
// take - ပထမ n ခု ယူခြင်း
let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
let first_three: Vec<&i32> = numbers.iter().take(3).collect();
println!("ပထမ ၃ ခု: {:?}", first_three); // [1, 2, 3]

// skip - ပထမ n ခု ကျော်ခြင်း
let last_three: Vec<&i32> = numbers.iter().skip(7).collect();
println!("နောက်ဆုံး ၃ ခု: {:?}", last_three); // [8, 9, 10]
```

## Terminal Operations (နောက်ဆုံး လုပ်ဆောင်ချက်များ)

### collect - စုစည်းခြင်း

```rust
// collect - iterator ကို collection အဖြစ် ပြောင်းလဲခြင်း
let numbers = vec![1, 2, 3, 4, 5];
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
println!("{:?}", doubled); // [2, 4, 6, 8, 10]
```

### sum, product, count

```rust
// sum - ပေါင်းခြင်း
let numbers = vec![1, 2, 3, 4, 5];
let total: i32 = numbers.iter().sum();
println!("စုစုပေါင်း: {}", total); // 15

// product - မြှောက်ခြင်း
let product: i32 = numbers.iter().product();
println!("မြှောက်လဒ်: {}", product); // 120

// count - ရေတွက်ခြင်း
let even_count = numbers.iter().filter(|x| *x % 2 == 0).count();
println!("စုံဂဏန်း အရေအတွက်: {}", even_count); // 2
```

### any နှင့် all

```rust
// any - condition နဲ့ ကိုက်ညီတာ တစ်ခုခု ရှိ/မရှိ
let numbers = vec![2, 4, 6, 8, 10];
let has_odd = numbers.iter().any(|x| x % 2 != 0);
println!("မ ဂဏန်း ပါလား: {}", has_odd); // false

// all - condition နဲ့ ကိုက်ညီတာ အားလုံး ဟုတ်/မဟုတ်
let all_even = numbers.iter().all(|x| x % 2 == 0);
println!("စုံဂဏန်း အားလုံးလား: {}", all_even); // true
```

### find နှင့် position

```rust
// find - condition နဲ့ ကိုက်ညီတဲ့ ပထမဆုံး item ရှာခြင်း
let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8];
let first_even = numbers.iter().find(|x| *x % 2 == 0);
println!("ပထမ စုံဂဏန်း: {:?}", first_even); // Some(2)

// position - condition နဲ့ ကိုက်ညီတဲ့ ပထမဆုံး index ရှာခြင်း
let pos = numbers.iter().position(|x| *x > 5);
println!("5 ထက် ကြီးတဲ့ ပထမ index: {:?}", pos); // Some(5)
```

### min, max

```rust
// min နှင့် max
let numbers = vec![34, 12, 78, 5, 42];
println!("အသေးဆုံး: {:?}", numbers.iter().min()); // Some(5)
println!("အကြီးဆုံး: {:?}", numbers.iter().max()); // Some(78)
```

### fold (reduce)

```rust
// fold - accumulator ဖြင့် ပေါင်းလုပ်ခြင်း
let numbers = vec![1, 2, 3, 4, 5];

let sum = numbers.iter().fold(0, |acc, x| acc + x);
println!("စုစုပေါင်း: {}", sum); // 15

// စာကြောင်း ပေါင်းစည်းခြင်း
let words = vec!["Rust", "is", "awesome"];
let sentence = words.iter().fold(String::new(), |mut acc, w| {
    if !acc.is_empty() {
        acc.push(' ');
    }
    acc.push_str(w);
    acc
});
println!("{}", sentence); // "Rust is awesome"
```

## ထပ်ကိန်း ပေါင်းစပ်သုံးခြင်း (Chaining Adapters)

```rust
// ထပ်ကိန်း adapter များ ပေါင်းစပ်သုံးခြင်း
let data = vec![
    ("မောင်", 85),
    ("မြင့်", 42),
    ("သိန်း", 78),
    ("အောင်", 95),
    ("ခင်", 60),
];

// ၆၀ ထက် ကြီးတဲ့ ကျောင်းသားတွေရဲ့ အမည်များ အက္ခရာစဉ် စီခြင်း
let mut top_students: Vec<&str> = data.iter()
    .filter(|(_, score)| *score > 60)        // ၆၀ ထက် ကြီးတာ ရွေး
    .map(|(name, _)| *name)                    // အမည် ယူ
    .collect();                                 // စုစည်း

top_students.sort(); // အက္ခရာစဉ် စီ

println!("ထိပ်တန်း ကျောင်းသားများ: {:?}", top_students);
// ["အောင်", "မောင်", "သိန်း"]
```

## ကိုယ်ပိုင် Iterator ဖန်တီးခြင်း

```rust
// ကိုယ်ပိုင် iterator ဖန်တီးခြင်း - 1 မှ စတဲ့ ဂဏန်းများ
struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Counter {
        Counter { count: 0, max }
    }
}

// Counter အတွက် Iterator implement လုပ်ခြင်း
impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None // ပြီးသွားပြီ
        }
    }
}

// သုံးကြည့်ခြင်း
let counter = Counter::new(5);
for num in counter {
    print!("{} ", num); // 1 2 3 4 5
}
println!();
```

## လက်တွေ့ ဥပမာ - စာရင်းအင်း တွက်ချက်ခြင်း

```rust
// အပျမ်းမျှ၊ အမြင့်ဆုံး၊ အနိမ့်ဆုံး တွက်ချက်ခြင်း
let temperatures = vec![28.5, 31.2, 29.8, 33.1, 30.5, 27.9, 32.0];

let avg = temperatures.iter().sum::<f64>() / temperatures.len() as f64;
let max_temp = temperatures.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
let min_temp = temperatures.iter().cloned().fold(f64::INFINITY, f64::min);

println!("အပျမ်းမျှ: {:.1}°C", avg);
println!("အမြင့်ဆုံး: {:.1}°C", max_temp);
println!("အနိမ့်ဆုံး: {:.1}°C", min_temp);

// 30°C ထက် ပူတဲ့ ရက် ရေတွက်ခြင်း
let hot_days = temperatures.iter().filter(|t| **t > 30.0).count();
println!("ပူတဲ့ရက်: {} ရက်", hot_days);
```

## လေ့ကျင့်ခန်းများ

### လေ့ကျင့်ခန်း ၁ - Iterator သုံးပြီး ဂဏန်းတွက်ချက်ခြင်း
```rust
// vec![1, 2, 3, ..., 100] ထဲက
// 1. စုံဂဏန်းတွေရဲ့ ပေါင်းလဒ် တွက်ပါ
// 2. 3 နဲ့စားကျန် 1 ဖြစ်တဲ့ ဂဏန်းတွေ စုစည်းပါ
// 3. ပထမ ၁၀ ခု စုံဂဏန်းတွေရဲ့ ပေါင်းလဒ် တွက်ပါ
```

### လေ့ကျင့်ခန်း ၂ - စာကြောင်း ပြုပြင်ခြင်း
```rust
// "  Hello, Rust World!  " ဆိုတဲ့ စာကြောင်းကို
// 1. trim() လုပ်ပါ
// 2. စာလုံးတွေ ခွဲထုတ်ပါ (split_whitespace)
// 3. lowercase ပြောင်းပါ
// 4. Vec<String> အဖြစ် စုစည်းပါ
```

### လေ့ကျင့်ခန်း ၃ - ကိုယ်ပိုင် Iterator
```rust
// Fibonacci iterator တစ်ခု ရေးပါ
// - ပထမ n ခု Fibonacci ဂဏန်းတွေ ပြန်ပေးပါ
// - Iterator trait implement လုပ်ပါ
```

## အကျဉ်းချုပ်

- ထပ်ကိန်း (Iterator) က element စုစည်းမှုကို တစ်ခုချင်းစီ လုပ်ဆောင်ပေးပါတယ်
- `iter()`, `iter_mut()`, `into_iter()` ဆိုပြီး သုံးမျိုး ရှိပါတယ်
- Adapter တွေက lazy ဖြစ်ပြီး terminal operation ခေါ်မှ အလုပ်လုပ်ပါတယ်
- အဓိက adapter တွေ: `map`, `filter`, `filter_map`, `flat_map`, `enumerate`, `zip`
- အဓိက terminal operations: `collect`, `sum`, `count`, `any`, `all`, `find`, `fold`
- `Iterator` trait ကို implement လုပ်ပြီး ကိုယ်ပိုင် iterator ဖန်တီးနိုင်ပါတယ်
