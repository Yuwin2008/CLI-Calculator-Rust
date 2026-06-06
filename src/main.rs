use std::io;

fn add(a: i32, b: i32) {
    println!("On Adding {} and {} we get {}", a, b, a + b);
}

fn sub(a: i32, b: i32) {
    if a > b {
        println!("On Subtracting {} and {} we get {}", a, b, a - b);
    } else {
        println!("On Subtracting {} and {} we get {}", b, a, b - a);
    }
}

fn prod(a: i32, b: i32) {
    println!("On Multiplying {} and {} we get {}", a, b, a * b);
}

fn div(a: i32, b: i32) {
    if b == 0 || a == 0 {
        println!("Division by zero is not allowed!");
    } else if a > b {
        println!("On Dividing {} and {} we get {}", a, b, a / b);
    } else {
        println!("On Dividing {} and {} we get {}", b, a, b / a);
    }
}

fn main() {
    let mut choice = String::from("y");

    println!("Welcome to the Calculator!");

    while choice.trim() == "y" {
        println!(
            "Choose an option number:
1. Addition
2. Subtraction
3. Multiplication
4. Division"
        );

        let mut opt = String::new();
        io::stdin()
            .read_line(&mut opt)
            .expect("Failed to read line");

        let opt: i32 = opt.trim().parse().expect("Please enter a number");

        println!("Enter the first number:");
        let mut num1 = String::new();
        io::stdin()
            .read_line(&mut num1)
            .expect("Failed to read line");

        let num1: i32 = num1.trim().parse().expect("Please enter a number");

        println!("Enter the second number:");
        let mut num2 = String::new();
        io::stdin()
            .read_line(&mut num2)
            .expect("Failed to read line");

        let num2: i32 = num2.trim().parse().expect("Please enter a number");

        match opt {
            1 => add(num1, num2),
            2 => sub(num1, num2),
            3 => prod(num1, num2),
            4 => div(num1, num2),
            _ => println!("Invalid option! Please choose a valid option number."),
        }

        println!("Do you want to perform another calculation? (y/n)");

        choice.clear();
        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line");
    }

    println!("Calculator closed.");
}
