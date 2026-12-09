use collatz::CollatzCollection;
use std::{fs, u128};
use std::io::{self, Write};

    
fn main() -> io::Result<()> {
    let mut collatz_collection = match fs::read_to_string("collatz_numbers.json") {
        Ok(file_content) if !file_content.trim().is_empty() => {
            serde_json::from_str(&file_content)?
        }
        Ok(_) | Err(_) => CollatzCollection::new(200000),
    };
    print!("Choose: a number to process (true) or process all until max (false): ");
    io::stdout().flush().expect("Failed to flush stdout"); // Ensures the prompt prints before waiting for input

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read line");
    let parsed_choice = choice.trim().parse::<bool>().expect("Please enter a valid boolean");
    if parsed_choice {
        let parsed_number = get_number_input();
        let collatz_number = collatz_collection.get(&parsed_number);
        println!("{:?}", collatz_number);
    } else {
        collatz_collection.process_collatz();
        print_collatz_collection(&collatz_collection);
    }
    
    // Save the JSON string to a file
    let json_data = serde_json::to_string_pretty(&collatz_collection)?;
    fs::write("collatz_numbers.json", json_data)?;
    Ok(())
}

fn get_number_input() -> u128 {
    print!("Enter a number: ");
    io::stdout().flush().expect("Failed to flush stdout"); // Ensures the prompt prints before waiting for input

    let mut number = String::new();
    io::stdin().read_line(&mut number).expect("Failed to read line");
    number.trim().parse::<u128>().expect("Please enter a valid number")
}

fn print_collatz_collection(collatz_collection: &CollatzCollection) {
    for (key, value) in &collatz_collection.numbers {
        println!("Number: {}, Max: {}, Iterations: {}", key, value.max, value.iterations);
    }
}
