# 🦀 Rust Programming Language - Myanmar Edition

**Rust ပရိုဂရမ်းမင်းဘာသာစကား - မြန်မာအက်ဒရှင်**

---

## စီမံကိန်းအကြောင်း

ဒီစီမံကိန်းဟာ [The Rust Programming Language](https://doc.rust-lang.org/book/) စာအုပ်ကို မြန်မာဘာသာဖြင့် ပြန်ဆိုထားခြင်းဖြစ်ပါတယ်။ Rust ဘာသာစကားကို မြန်မာ developer များ လွယ်ကူစွာ လေ့လာနိုင်ရန် ရည်ရွယ်ပါတယ်။

## Rust ဆိုတာဘာလဲ?

Rust သည် စွမ်းဆောင်ရည်မြင့်မားပြီး ဘေးကင်းလုံခြုံသော system programming language တစ်ခုဖြစ်ပါတယ်။ Mozilla မှ စတင်ဖန်တီးခဲ့ပြီး ယခုအခါ Rust Foundation မှ ထိန်းသိမ်းထားပါတယ်။ Rust ၏ အဓိကအားသာချက်များမှာ -

- **စွမ်းဆောင်ရည် (Performance)** - C/C++ နှင့် ယှဉ်နိုင်သော အမြန်နှုန်း
- **ဘေးကင်းလုံခြုံမှု (Safety)** - memory safety ကို compile time တွင် အာမခံချက်ပေးခြင်း
- **တပြိုင်နက်လုပ်ဆောင်ခြင်း (Concurrency)** - data race မရှိဘဲ concurrent code ရေးနိုင်ခြင်း
- **ပိုင်ဆိုင်မှုစနစ် (Ownership System)** - garbage collector မလိုဘဲ memory ကို စီမံခန့်ခွဲခြင်း

## ဒီစာအုပ်မှာဘာတွေပါလဲ?

ဒီလမ်းညွှန်စာအုပ်မှာ Rust ၏ အခြေခံမှ အဆင့်မြင့်အထိ အောက်ပါအကြောင်းအရာများကို လေ့လာနိုင်ပါတယ် -

1. **Rust စတင်အသုံးပြုခြင်း** - Installation, Hello World, Cargo
2. **Guessing Game ဂိမ်း** - လက်တွေ့လုပ်ဆောင်မှုဖြင့် သင်ယူခြင်း
3. **ဘုံပရိုဂရမ်းမင်းသဘောတရားများ** - Variables, Data Types, Functions, Control Flow
4. **ပိုင်ဆိုင်မှု (Ownership)** - Rust ၏ အဓိကသော့ချက် concept
5. **Struct များ** - custom data types ဖန်တီးခြင်း
6. **Enum များနှင့် Pattern Matching** - variant types များ
7. **ပရိုဂရမ်စီမံခန့်ခွဲခြင်း** - Packages, Crates, Modules
8. **Collections များ** - Vec, String, HashMap
9. **Error Handling** - Result, Option, panic!
10. **Generics, Traits, Lifetimes** - အဆင့်မြင့် type system
11. **Testing** - automated tests ရေးခြင်း
12. **I/O Project** - minigrep command-line tool
13. **Closures နှင့် Iterators** - functional programming features
14. **Cargo** - advanced features
15. **Smart Pointers** - Box, Rc, RefCell
16. **Concurrency** - threads, message passing, mutex
17. **Async/Await** - asynchronous programming
18. **OOP patterns** - object-oriented programming in Rust
19. **Patterns** - advanced pattern matching
20. **Advanced Topics** - unsafe, macros, traits
21. **Multithreaded Web Server** - final project

## အသုံးပြုပုံ

### mdBook ဖြင့်ဖတ်ရှုခြင်း

```bash
# mdBook install
cargo install mdbook

# Build
cd rust-book-myanmar
mdbook build

# Serve (local server)
mdbook serve
# http://localhost:3000 တွင် ဖတ်ရှုနိုင်ပါတယ်
```

### Examples များ run ခြင်း

```bash
# ဥပမာ - Hello World
cd examples/ch01_hello
cargo run

# သို့မဟုတ်
rustc examples/ch01_hello/main.rs -o hello && ./hello
```

## ပူးပေါင်းပါဝင်ခြင်း

ဒီစီမံကိန်းကို ပိုမိုကောင်းမွန်အောင် ကူညီလိုပါက [CONTRIBUTING.md](CONTRIBUTING.md) ကို ဖတ်ရှုပါ။

## License

ဒီစီမံကိန်းကို [MIT License](LICENSE) ဖြင့် ထုတ်ဝေထားပါတယ်။

---

🦀 **Rust ကို မြန်မာဘာသာဖြင့် သင်ယူကြစို့!**
