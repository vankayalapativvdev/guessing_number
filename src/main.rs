use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("failed to read line");

    println!("You guessed: {}", guess);
}


// To obtain user input and then print the result as output, we need to bring the 'io' (Input/Output) library into scope.
// The 'io' library comes from the standard library, Which is included with the Rust Installation.
// We do this by adding the line 'use std::io' at the top of our file.


// The fn main() function declares a new function called main that takes no parameters and returns nothing.
// Now, printlin! is a macro that prints text to the console. 
// By default, variables in Rust are Immutable, meaning that once a value is assigned to a variable, it cannot be changed.
// to make a variable mutable, we add the 'mut' keyword before the variable name.
// Here, We create a mutable variable 'guess' and set its initial value to a new, empty String.
// We call io::stdin to get a handle to the standard input of the terminal.
// We call the read_line method on that handle, Which takes a mutable reference to a String as an argument and appends the input to that String.
// The expect method is called on the Result returned by read_line.
// If read_line returns an Err value, expect will cause the program to crash and display the provided error message 'failed to read line'.
// If read_line is successful, expect will return the value inside the ok variant, which we don't use in this case.
// Finally, We print the value of guess to the console using another println! macro call.