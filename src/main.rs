use std::collections::HashMap;
use std::io::{self, Write};

fn main() {
    let mut bills: HashMap<String, f64> = HashMap::new();

    loop {
        println!("\n===== Bill Manager =====");
        println!("1. Add bill");
        println!("2. View bills");
        println!("3. Remove bill");
        println!("4. Edit bill");
        println!("5. Exit");

        let choice = get_input("Choose an option: ");

        match choice.as_str() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option. Try again."),
        }
    }
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

fn add_bill(bills: &mut HashMap<String, f64>) {
    let name = get_input("Enter bill name: ");

    if name.is_empty() {
        println!("Bill name cannot be empty.");
        return;
    }

    let amount_input = get_input("Enter amount owed: ");

    let amount: f64 = match amount_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid amount.");
            return;
        }
    };

    bills.insert(name.clone(), amount);
    println!("Bill '{}' added successfully.", name);
}

fn view_bills(bills: &HashMap<String, f64>) {
    if bills.is_empty() {
        println!("No bills available.");
        return;
    }

    println!("\n===== Existing Bills =====");

    let mut total = 0.0;

    for (name, amount) in bills {
        println!("{} - Ksh {:.2}", name, amount);
        total += amount;
    }

    println!("-------------------------");
    println!("Total owed: Ksh {:.2}", total);
}

fn remove_bill(bills: &mut HashMap<String, f64>) {
    if bills.is_empty() {
        println!("No bills to remove.");
        return;
    }

    view_bills(bills);

    let name = get_input("Enter bill name to remove, or type 'back' to go back: ");

    if name.to_lowercase() == "back" {
        println!("Going back...");
        return;
    }

    match bills.remove(&name) {
        Some(_) => println!("Bill '{}' removed successfully.", name),
        None => println!("Bill not found."),
    }
}

fn edit_bill(bills: &mut HashMap<String, f64>) {
    if bills.is_empty() {
        println!("No bills to edit.");
        return;
    }

    view_bills(bills);

    let old_name = get_input("Enter bill name to edit, or type 'back' to go back: ");

    if old_name.to_lowercase() == "back" {
        println!("Going back...");
        return;
    }

    if !bills.contains_key(&old_name) {
        println!("Bill not found.");
        return;
    }

    let new_name = get_input("Enter new bill name, or type 'back' to cancel: ");

    if new_name.to_lowercase() == "back" {
        println!("Edit cancelled.");
        return;
    }

    let new_amount_input = get_input("Enter new amount owed, or type 'back' to cancel: ");

    if new_amount_input.to_lowercase() == "back" {
        println!("Edit cancelled.");
        return;
    }

    let new_amount: f64 = match new_amount_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid amount.");
            return;
        }
    };

    bills.remove(&old_name);
    bills.insert(new_name.clone(), new_amount);

    println!("Bill updated successfully.");
}