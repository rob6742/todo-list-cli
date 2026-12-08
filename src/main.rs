use std::io;

fn main() {
    let mut todos: Vec<String> = Vec::new();
    // define variable todos as a vec String
    println!("Insert a todo (type 'done' to finish):");

    loop {
        let mut user_input = String::new();

        io::stdin()
            .read_line(&mut user_input)
            .expect("ERROR: failed to read input!");
        // reads user input

        let user_input = user_input.trim().to_lowercase(); // removes spaces and make it lowercase

        if user_input == "done" {
            // breaks when done
            break;
        }

        if user_input.is_empty() {
            // if input is empty display a error messagem and continue loop
            println!("cannot be empty!");
            continue;
        }
        todos.push(user_input.to_string());
    }

    println!("Your todo list:");

    for (index, todo) in todos.iter().enumerate() {
        println!("{}: {}", index + 1, todo);
    }
}
