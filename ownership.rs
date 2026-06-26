pub fn run() {
    // -- Move semantics
    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED into s2
    // println!("{}", s1); // s1 is invalid after being moved. This would NOT compile. Try it!
    println!("{}", s2);

    let s2 = s2.clone(); // deep copy — both valid now
    println!("s2 = {}", s2);

    // -- Clone (deep copy)
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("{} {}", s3, s4); // Both valid

    // -- Borrowing (immutable reference)
    let s5 = String::from("Rust is great");
    let length = calculate_length(&s5); // pass reference
    println!("'{}' has {} characters", s5, length);

    // TODO 5: first_word
    let sentence = String::from("Hello Rustacean");
    let word = first_word(&sentence);
    println!("First word: {}", word);
}

fn calculate_length(s: &String) -> usize {
    s.len() // s is borrowed; not dropped at end of scope
}

// TODO 5 — implement first_word below
// Hint: Use .find(' ') to locate the first space, then slice with &s[..pos]. Return type is &str (string slice).
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(pos) => &s[..pos],
        None => s, // no space means the whole string is one word
    }
}
