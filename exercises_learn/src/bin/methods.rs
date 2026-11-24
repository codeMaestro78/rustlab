#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

impl  RectangleAssosciate {
    

}

fn main() {
    let rect = Rectangle {
        width: 30,
        height: 40,
    };

    // Methods with more parameters.
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    if rect.width() {
        println!("The rectangle has a nonzero width; it is {}", rect.width);
    }

    println!(
        "The area of the rectangle is {} square pixels.",
        rect.area()
    );
}
