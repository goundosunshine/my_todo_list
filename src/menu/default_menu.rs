use super::task_menu::task_menu;
use crate::models::appdata::Appdata;
use super::list_menu::list_menu;
use std::process;
use std::{default, io};

pub fn default_menu( appdata : &mut Appdata){
    loop {
        println!("Hello to the todo list");
        println!("Please choose your action:");
        println!("1/ Task Menu, 2/ List Menu, 3/Export Menue, 0/ Exit");
        let mut choice = String::new();
        if let Err(_) = io::stdin().read_line(&mut choice) {
            eprintln!("Failed to read line. Please try again.");
            continue;  // Exit the current function to avoid further execution
        }
        let my_intchoice: i32 = match choice.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("Invalid input. Please enter a number.");
                continue;  // Call the menu function again for a valid choice
            }
        };
        match my_intchoice {
            1 => {
                // Task Menu
                println!("You have chosen the Task Menu");
                // Call the task menu function 
                task_menu(appdata);
            },
            2 => {
                // List Menu
                println!("You have chosen the List Menu");
                // Call the list menu function 
                list_menu(appdata);
            },
            3 => {
                // Export Menu
                println!("You have chosen the Export Menu");
                // Call the export menu function 
            },
            0 => {
                // Exit
                println!("Exiting the application. Goodbye!");
                process::exit(0);
            },
            _ => {
                eprintln!("Invalid choice. Please enter a valid number : 0, 1, 2, or 3.");
                continue; 
            }
        }

    }

}