// ============================================================
// အခန်း ၅ - Methods (method များ)
// impl blocks, methods, associated functions, self/&self/&mut self
// ============================================================

#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

// ---- impl block - method များသတ်မှတ်ခြင်း ----
impl Rectangle {
    // ---- Associated Function (self parameter မပါ) ----
    // Constructor အဖြစ်သုံး (String::from လိုမျိုး)
    fn new(width: f64, height: f64) -> Rectangle {
        Rectangle { width, height }
    }

    // square ဖန်တီးတဲ့ associated function
    fn square(size: f64) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }

    // ---- Method (&self - immutable borrow) ----
    // ဧရိယာတွက်
    fn area(&self) -> f64 {
        self.width * self.height
    }

    // ပတ်လည်တွက်
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    // စတုဂံလားစစ်
    fn is_square(&self) -> bool {
        self.width == self.height
    }

    // ---- Method (&mut self - mutable borrow) ----
    // အရွယ်အစားပြောင်း
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }

    // ---- Method (self - ownership ယူ) ----
    // စတုဂံကို string အဖြစ်ပြောင်းပြီး consume
    fn into_description(self) -> String {
        format!("{}×{} rectangle", self.width, self.height)
    }

    // နှစ်ခုထဲက ပိုကြီးတဲ့ဟာပြန်
    fn max(self, other: Rectangle) -> Rectangle {
        if self.area() >= other.area() { self } else { other }
    }
}

// ---- ထပ်တဲ့ impl block ရေးနိုင် ----
impl Rectangle {
    fn describe(&self) -> String {
        format!("Rectangle {}×{} (area={:.1})",
            self.width, self.height, self.area())
    }
}

// ---- နောက်ထပ် struct ဥပမာ ----
#[derive(Debug)]
struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn new(owner: &str, initial: f64) -> BankAccount {
        BankAccount {
            owner: String::from(owner),
            balance: initial,
        }
    }

    fn deposit(&mut self, amount: f64) {
        self.balance += amount;
        println!("💵 +{:.0} → balance: {:.0}", amount, self.balance);
    }

    fn withdraw(&mut self, amount: f64) -> bool {
        if amount > self.balance {
            println!("❌ လက်ကျန်မလုံလောက်ပါ!");
            return false;
        }
        self.balance -= amount;
        println!("💸 -{:.0} → balance: {:.0}", amount, self.balance);
        true
    }

    fn balance(&self) -> f64 {
        self.balance
    }
}

fn main() {
    // ---- Associated function ဖြင့်ဖန်တီး ----
    println!("--- Associated Functions ---");
    let rect1 = Rectangle::new(10.0, 20.0);
    let rect2 = Rectangle::square(15.0);
    println!("rect1: {:?}", rect1);
    println!("rect2 (square): {:?}", rect2);

    // ---- methods ခေါ်သုံးခြင်း ----
    println!("\n--- Methods ---");
    println!("area = {:.1}", rect1.area());
    println!("perimeter = {:.1}", rect1.perimeter());
    println!("is_square = {}", rect1.is_square());
    println!("rect2 is_square = {}", rect2.is_square());
    println!("describe: {}", rect1.describe());

    // ---- &mut self method ----
    println!("\n--- Mutable Methods ---");
    let mut rect3 = Rectangle::new(5.0, 10.0);
    println!("before scale: {:?}", rect3);
    rect3.scale(2.0);
    println!("after scale(2): {:?}", rect3);

    // ---- BankAccount ဥပမာ ----
    println!("\n--- BankAccount ---");
    let mut account = BankAccount::new("မောင်", 10000.0);
    println!("{} ၏ အကောင့်: {:.0}", account.owner, account.balance());

    account.deposit(5000.0);
    account.deposit(3000.0);
    account.withdraw(2000.0);
    account.withdraw(20000.0); // လက်ကျန်မလုံ
    println!("နောက်ဆုံး balance: {:.0}", account.balance());

    // ---- self (ownership ယူ) ----
    println!("\n--- Consume self ---");
    let desc = rect1.into_description();
    println!("description: {}", desc);
    // println!("{:?}", rect1); // ❌ move ဖြစ်ပြီး

    // ---- method chaining pattern ----
    println!("\n--- Method chaining ---");
    let mut data = vec![3, 1, 4, 1, 5, 9, 2, 6];
    data.sort();
    data.dedup();
    println!("sorted unique: {:?}", data);
}
