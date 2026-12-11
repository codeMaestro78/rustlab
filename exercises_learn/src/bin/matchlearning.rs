//Rust has an extremely powerful control flow construct called match that allows you to compare a value against a
// series of patterns and then execute code based on which pattern matches.

enum Coins {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coins) -> u8 {
    match coin {
        Coins::Penny => 1,
        Coins::Nickel => 5,
        Coins::Dime => 10,
        Coins::Quarter => 25,
    }
}

#[derive(Debug)]
enum UsState {
    ALBAMA,
    ALASKA,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_state_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

//The Option<T> match Pattern

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

// Matches Are Exhaustive

fn plus_one_ex(x: Option<i32>) -> Option<i32> {
    match x {
        Some(i) => Some(i + 1),
    }
}
fn main() {
    let ex = Coin::Quarter(UsState::ALASKA);
    let value = value_in_state_cents(ex);
    println!("Coin value: {value} cents");

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    // let eight = Some(8);
    // let nine = plus_one_ex(eight);
    // let none = plus_one_ex(None); // Error Because here we have not covered the None case.

    println!("{six:?}");
    println!("{none:?}");

    // println!("{nine:?}");
    // println!("{none:?}");   Error Because
}
