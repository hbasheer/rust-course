mod bank {
    pub struct Account {
        balance: i64,
    }

    impl Account {
        pub fn new() -> Self {
            Account { balance: 0 }
        }
    }
}

fn main() {
    let acct = bank::Account::new();
    println!("{}", acct.balance); // error[E0616]: field `balance` of struct `Account` is private
}
