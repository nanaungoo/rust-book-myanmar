# အခန်း ၁၆ - တစ်ပြိုင်နက် (Concurrency)

## တစ်ပြိုင်နက် (Concurrency) ဆိုတာ ဘာလဲ?

တစ်ပြိုင်နက် (Concurrency) ဆိုတာ program ရဲ့ အစိတ်အပိုင်းတွေကို **တစ်ပြိုင်နက်တည်း** လုပ်ဆောင်ခြင်း ဖြစ်ပါတယ်။ Rust က concurrency ကို compile-time မှာ စစ်ဆေးပေးတဲ့ **"Fearless Concurrency"** ကို ပေးပါတယ်။

## Rust ရဲ့ Concurrency Advantage

Rust ရဲ့ ownership system ကြောင့်:
- **Data race** - compile-time မှာ ကာကွယ်ပေးတယ်
- **Deadlock** - အများစုကို ကာကွယ်ပေးတယ်
- **Thread safety** - type system ဖြင့် အာမခံပေးတယ်

## တစ်ပြိုင်နက် ပုံစံ နှစ်မျိုး

```rust
// 1. Thread-based concurrency - OS thread တွေ သုံးခြင်း
// 2. Async concurrency - single-thread ပေါ်မှာ task တွေ ပြောင်းလဲလုပ်ခြင်း
```

## ဤအခန်းတွင် လေ့လာရမည့်အရာများ

- **Thread များ** - OS thread ဖြင့် တစ်ပြိုင်နက် လုပ်ဆောင်ခြင်း
- **Message Passing** - channel ဖြင့် thread များကြား ဆက်သွယ်ခြင်း
- **Shared State** - mutex ဖြင့် data မျှဝေခြင်း

## နောက်အခန်း

- [ch16-01-threads.md](ch16-01-threads.md) - Thread များ
- [ch16-02-message-passing.md](ch16-02-message-passing.md) - Message Passing
- [ch16-03-shared-state.md](ch16-03-shared-state.md) - Shared State
