# Struct များ သတ်မှတ်ခြင်း

Struct သည် related values များကို named fields များဖြင့် စုစည်းပေးပါတယ်။

## Struct ဖန်တီးခြင်း

```rust
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

fn main() {
    let user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };
    
    println!("Username: {}", user1.username);
    println!("Email: {}", user1.email);
}
```

## Mutable Struct

```rust
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

fn main() {
    let mut user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };
    
    user1.email = String::from("anotheremail@example.com");
    println!("New email: {}", user1.email);
}
```

## Field Init Shorthand

```rust
fn build_user(email: String, username: String) -> User {
    User {
        email,      // email: email နှင့် တူပါတယ်
        username,   // username: username နှင့် တူပါတယ်
        active: true,
        sign_in_count: 1,
    }
}
```

## Struct Update Syntax

```rust
fn main() {
    let user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };
    
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1 // user1 ရဲ့ ကျန် fields များကို ယူပါတယ်
    };
}
```

## Tuple Struct

Named fields မပါဘဲ struct ဖန်တီးခြင်း -

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    
    println!("Black: ({}, {}, {})", black.0, black.1, black.2);
}
```

## Unit-Like Struct

Field မပါသော struct -

```rust
struct AlwaysEqual;

fn main() {
    let _subject = AlwaysEqual;
}
```

## Ownership နှင့် Struct

```rust
struct User {
    username: String, // owned String
    email: String,    // owned String
    active: bool,
}

fn main() {
    let user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
    };
    // user1 ကို drop လုပ်တဲ့အခါ String fields များကိုလည်း drop လုပ်ပါတယ်
}
```

---

## လေ့ကျင့်ခန်း

1. `Book` struct ဖန်တီးပါ (title, author, pages, available)
2. `Book` instance ဖန်တီးပြီး print လုပ်ပါ
3. Struct update syntax သုံးပါ
4. Tuple struct ဖန်တီးပါ

ဆက်လက်ဖတ်ရှုပါ → [Struct ဥပမာများ](ch05-02-example-structs.md)
