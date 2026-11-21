// loose variables → tuple → struct → derive Debug → dbg!
//    (unclear)      (anonymous)  (named)   (inspectable)  (traceable)

// fn main() {
//     let width = 20;
//     let height = 50;
//
//     println!("The area is {} ", area(width, height));
// }
//
// fn area(width: u32, height: u32) -> u32 {
//     width * height
// }

// Refactoring with tuples

// fn main() {
//     let react = (30, 50);
//
//     println!("The area is {} ", area(react));
// }
//
// fn area(dimenstions: (u32, u32)) -> u32 {
//     dimenstions.0 * dimenstions.1
// }

// Refactoring with structs
//
// struct Rectangle {
//     width: u32,
//     height: u32,
// }
//
// fn main() {
//     let mut rec = Rectangle {
//         width: 30,
//         height: 50,
//     };
//
//     rec.height = 40;
//
//     println!("The area is {} ", area(rec));
// }
//
// fn area(rect: Rectangle) -> u32 {
//     rect.width * rect.height
// }

//  Adding fucntionality with  derived traits.
// #[derive(Debug)]
// struct Rectangle {
//     width: u32,
//     height: u32,
// }
//
// fn main() {
//     let rec = Rectangle {
//         width: 30,
//         height: 40,
//     };
//
//     println!("rect is: {rec:#?}");
// }
// Let’s try it! The println! macro call will now look like println!("rect1 is {rect1:?}");. Putting the specifier :? inside the curly brackets tells println!
// we want to use an output format called Debug.
// The Debug trait enables us to print our struct in a way that is useful for developers so that we can see its value while we’re debugging our code.
// error[E0277]: `Rectangle` doesn't implement `std::fmt::Display`

// Another method to use is dbg!

// #[derive(Debug)]
// struct Rectangle {
//     width: u32,
//     height: u32,
// }
//
// fn main() {
//     let scale = 4;
//     let mut rect = Rectangle {
//         width: dbg!(30 * scale),
//         height: 50,
//     };
//     dbg!(&rect);
//
//     rect.height = 60;
//
//     dbg!(&rect);
// }

// Below is the proper example

#[derive(Debug)]
struct ServerConfig {
    host: String,
    port: u16,
    max_clients: u16,
    timeout_ms: u64,
}

fn bind_addr(cfg: &ServerConfig) -> String {
    format!("{}:{}", cfg.host, cfg.port)
}

fn main() {
    let config = ServerConfig {
        host: String::from("127.0.0.1"),
        port: 6379,
        max_clients: 128,
        timeout_ms: 5_000,
    };

    println!("listen on {}", bind_addr(&config));
    println!(
        "limits: {} clients, {} ms",
        config.max_clients, config.timeout_ms
    );

    println!("config = {config:?}");
    println!("config = {config:#?}");

    let port = dbg!(6000 + 379);
    let config = ServerConfig { port, ..config };
    dbg!(&config);
}
