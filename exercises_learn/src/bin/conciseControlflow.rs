//Concise Control Flow with if let and let...else
// The if let syntax lets you combine if and let into a less verbose way to handle values that match one
// pattern while ignoring the rest.

// fn main() {
//     let config_max = Some(3u8);
//     match config_max {
//         Some(max) => {
//             println!("The maximum is configured to be {max}");
//         }
//         _ => (),
//     }
// }

// We can write above into shorter way
//
#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year > 1959,
        }
    }
}

//
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

// fn describe_state_quarter(coin: Coin) -> Option<String> {
//     if let Coin::Quarter(state) = coin {
//         if state.existed_in(1900) {
//             Some(format!("{state:?}is pretty old, for America!"))
//         } else {
//             Some(format!("{state:?} is relatively new."))
//         }
//     } else {
//         None
//     }
// }

//  we have a let else pattern

fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

fn main() {
    if let Some(desc) = describe_state_quarter(Coin::Quarter(UsState::Alaska)) {
        println!("{desc}")
    }
}
//
// fn main() {
//     // let config_max = Some(3u8);
//     // if let Some(max) = config_max {
//     //     println!("The maximum is configured to be {max}");
//     // }
//
//     let coin = Coin::Penny;
//     let mut count = 0;
//     if let Coin::Quarter(state) = coin {
//         println!("State quarter from {state:?}!");
//     } else {
//         count += 1;
//     }
//
//     println!("{count}")
// }

// Staying on the “Happy Path” with let...else
