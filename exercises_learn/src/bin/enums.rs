enum IpAddrKind {
    V4,
    V6,
}

struct IpAddr {
    kind: IpAddrKind,
    adrr: String,
}

// Rather than an enum inside struct as above , we can put
// data directly into each enum variant.
#[derive(Debug)]
enum IpAddr1 {
    V4(String),
    V6(String),
}

// There is another advantage to using an enum rather than a struct:
// / Each variant can have a differnt types and amounts of associated data.

enum IpAddr2 {
    V4(u8, u8, u8, u8),
    V6(String),
}

// Enums Values
//
// let four = IpAddrKind::V4;
// let six = IpAddrKind::V6;

// another type of enums

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        // method body would be defined here
    }
}

fn route(ip_kind: IpAddrKind) {}

//  ANother Variant is Option Enum

//The Option type encodes the very common scenario
// in which a value could be something, or it could be nothing.
// defined by the standard library as follows:

// enum Option<T> {
//     None,
//     Some(T),
// }

fn main() {
    route(IpAddrKind::V4);
    route(IpAddrKind::V6);

    let home = IpAddr {
        kind: IpAddrKind::V4,
        adrr: String::from("127.0.0.1"),
    };

    let loopback = IpAddr {
        kind: IpAddrKind::V6,
        adrr: String::from("::1"),
    };

    let home1 = IpAddr1::V4(String::from("127.0.0.1"));
    let loopback1 = IpAddr1::V6(String::from("::1"));

    let home2 = IpAddr2::V4(127, 0, 0, 1);
    let loopback2 = IpAddr2::V6(String::from("::1"));

    dbg!(home1);
    dbg!(loopback1);

    let m = Message::Write(String::from("Hello"));
    m.call();

    let some_number = Some(5);
    let some_char = Some('e');

    let absent_number: Option<i32> = None;
}

// Where structs give you a way of grouping together related fields and data, like a Rectangle with its width and height,
// enums give you a way of saying a value is one of a possible set of values.
