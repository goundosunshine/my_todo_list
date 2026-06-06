
use crate::models::appdata::Appdata;
use crate::models::list::List;
use super::default_menu::default_menu;
use std::{default, io};

pub fn list_menu(appdata : &mut Appdata){
    loop{
        println!("You are in the list menu");
        println!("Please choose your action:");
        println!("1/ New List , 2/ Delete a list, 3/ Display a list, 4/ Display all lists,0/ Return to home");

        let mut choice = String::new();
        if let Err(_) = io::stdin().read_line(&mut choice) {
            eprintln!("Failed to read line. Please try again.");
            continue;
        }

        let my_intchoice: i32 = match choice.trim().parse() {
            Ok(n)=>n,
            Err(_)=>{
                eprintln!("Invalid input. Please enter a number.");
                continue;
            }
        };
        
        match my_intchoice {
            1 => { // New List
                println!("You have chosen to create a new list");
                // Call the new list function 
                appdata.create_list();
            },
            2 => { // Delete a list
                println!("You have chosen to delete a list");
                appdata.delete_list();
        
            },
            3 => {
                // Display a list
                println!("You have chosen to display a list");
                let my_choice = appdata.choose_list();
                my_choice.display_list();

            },
            4 => {
                // Display all lists
                println!("You have chosen to display all lists");
                // Call the display all lists function 
                appdata.display_all_list();
       
            },
            0 => {
                // Return to home
                println!("Returning to home menu");
                return;            },
            _ => {
                eprintln!("Invalid choice. Please enter a valid number : 0, 1, 2, 3 or 4.");
                continue; // Call the menu function again for a valid choice
            }
        }

        default_menu(appdata);

    }
    

}
