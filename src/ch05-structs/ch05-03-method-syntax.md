# Method Syntax

Methods များသည် struct နှင့် ဆက်စပ်သော function များဖြစ်ပါတယ်။ `impl` block ထဲမှာ သတ်မှတ်ပါတယ်။

## Method သတ်မှတ်ခြင်း

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}

fn main() {
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    
    println!("Area: {}", rect.area());
    println!("Perimeter: {}", rect.perimeter());
}
```

- `&self` - `self: &Self` ၏ shorthand, struct instance ကို reference လုပ်ပါတယ်
- `&mut self` - mutable reference
- `self` - ownership ယူပါတယ်

## Method အမျိုမျိုး

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // immutable reference
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    // mutable reference
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
    
    // ownership ယူခြင်း
    fn into_square(self) -> Rectangle {
        let size = self.width.min(self.height);
        Rectangle {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let mut rect = Rectangle { width: 30, height: 50 };
    println!("Area: {}", rect.area());
    
    rect.scale(2);
    println!("After scaling: {:?}", rect);
    
    let square = rect.into_square();
    println!("Square: {:?}", square);
    // println!("{:?}", rect); // Error! ownership ဆုံးရှုံးသွားပြီ
}
```

## Associated Functions

`self` parameter မပါသော function များကို associated function လို့ ခေါ်ပါတယ် -

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }
    
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect = Rectangle::new(30, 50);
    let sq = Rectangle::square(20);
    
    println!("rect: {:?}", rect);
    println!("square: {:?}", sq);
}
```

## Multiple impl Blocks

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    let rect2 = Rectangle { width: 10, height: 40 };
    
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
}
```

---

## လေ့ကျင့်ခန်း

1. `Circle` struct ဖန်တီးပြီး area, circumference method ရေးပါ
2. Associated function `new` ဖြင့် instance ဖန်တီးပါ
3. `impl` block ၂ ခု သုံးကြည့်ပါ
