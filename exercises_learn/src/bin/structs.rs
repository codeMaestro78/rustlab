struct User {
    active: bool,
    name: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let mut users = build_user(
        String::from("devarshi@gmail.com"),
        String::from("Devarshilalani"),
    );
    users.email = String::from("devarshi.lalani78@gmail.com");
    println!("{}", users.email);

    let user2 = User {
        email: String::from("justchecking@gmail.com"),
        ..users
    };

    println!("{}", user2.email);
    println!("{}", user2.name);

    println!(
        "8888888888888888888888888888888888888888888888888888888888888888888888888888888888888"
    );

    let user3 = User {
        active: user2.active,
        name: user2.name,
        email: String::from("another@example.com"),
        sign_in_count: users.sign_in_count,
    };

    println!(
        "{} <{}>, active: {}, sign-ins: {}",
        user3.name, user3.email, user3.active, user3.sign_in_count
    );

    println!("____________________________TUPLE STRUCTS____________________________");

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("Black: ({}, {}, {})", black.0, black.1, black.2);
    println!("Origin: ({}, {}, {})", origin.0, origin.1, origin.2);
}

// 4. Field init shorthand
// When the parameter name equals the field name, email: email collapses to email:
fn build_user(email: String, name: String) -> User {
    User {
        active: true,
        name,
        email,
        sign_in_count: 5,
    }
}

// Creating Different Types with Tuple Structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
