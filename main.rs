mod ownership;

fn main() {
    // =========================================================
    // Exercise A — Hello, world! (default from cargo new)
    // =========================================================
    println!("Hello, world!");

    // =========================================================
    // Exercise B — Variables & Data Types
    // =========================================================

    // Immutable variable
    let x = 5;
    println!("x = {}", x);

    // TODO 1: Mutable variable
    let mut y = 10;
    println!("y before = {}", y);
    y = 5;
    println!("y after = {}", y);

    // TODO 2: Declare a float f64 called `pi` with value 3.14159
    let pi: f64 = 3.14159;
    println!("pi = {}", pi);

    // TODO 3: Declare a boolean called `is_learning`, set to true
    let is_learning: bool = true;
    println!("is_learning = {}", is_learning);

    // TODO 4: Declare a char called `grade`, set to 'A'
    let grade: char = 'A';
    println!("grade = {}", grade);

    // Shadowing — print all three variables using println!
    let z = "42";
    let z = z.parse::<u32>().expect("Not a number!"); // z is now u32
    println!("Parsed z = {}", z);

    // =========================================================
    // Exercise C — Ownership & Borrowing (in src/ownership.rs)
    // =========================================================
    ownership::run();

    // =========================================================
    // Exercise D — Functions
    // =========================================================

    // add and greet are already provided
    println!("{}", add(3, 7));
    println!("{}", greet("Rustacean"));

    // TODO 6: Recursive factorial — print factorial(10)
    println!("10! = {}", factorial(10));
}

// --- Exercise D helpers ---

fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon = expression = return value
}

fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

// TODO 6 — recursive factorial
fn factorial(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}
