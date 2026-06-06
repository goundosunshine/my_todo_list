// Module for the task menu, where the user can create, delete, update, display and archive tasks.
use crate::models::appdata::Appdata;
use crate::models::task::Task;
use super::default_menu::default_menu;
use std::{default, io};

fn confirmation() -> bool {
    let mut confirmation = String::new();
    println!("Verify the information. Do you confirm the action? (y/n)");
    io::stdin().read_line(&mut confirmation).expect("Failed to read line");
    let confirmation = confirmation.trim().to_lowercase();
    if confirmation != "y" { 
        println!("Task creation cancelled. Returning to task menu.");
        return false;
    }
    return true;
}
/***********************************************NEW TASK********************************************************** */
pub fn new_task(appdata: &mut Appdata){

    // Creating the new task
    let my_task = Task::new(); 
    let mut new_task:Task;
    match my_task {
        Ok(task) => new_task = task,
        Err(e) => {
            println!("Error creating task: {}", e);
            default_menu(appdata);
            return;
        }
    }

    new_task.displays(); // Display the new task to the user for confirmation
    let confirmed = confirmation();
    if !confirmed {
        default_menu(appdata);
        return;
    }
    confirmed_add_task(appdata, new_task);

}

pub fn confirmed_add_task(appdata: &mut Appdata, new_task: Task) {

    println!("Where do you want to add the task?");
    println!("1/ Add to the flow");
    println!("2/ Add to a list");
    println!("0/ Return to home");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read line");
    let my_intchoice: i32 = choice.trim().parse().unwrap();
    if my_intchoice == 1 || my_intchoice == 0 {
        appdata.list[0].add_task(new_task);
        println!("Task added to the default list");
        task_menu(appdata);
        
    } else if my_intchoice == 2{
        appdata.list[0].add_task(new_task.clone()); // Add by default the task to the flow
        // Avec AppData sélectionner la liste en question puis ajouter 
        let mut selected_list = appdata.choose_list();
        println!("You have chosen the list {}", selected_list.name);
        selected_list.add_task(new_task);
        println!("Task added to the selected list");
        task_menu(appdata);

    } ;
}

/************************************************GET TASK********************************************************** */   
pub fn get_task( appdata : &mut Appdata) -> Task {
    println!("You are choosing a task");
    let choice_list = appdata.choose_list();
    let choice_task = choice_list.choose_task();
    return choice_task;
}

/*****************************************************UPDATE TASK********************************************************** */
pub fn update_task(appdata: &mut Appdata) {
    let mut mytask = get_task(appdata);
    let mut choice = String::new();
    println!("What do you want to update? 1/Description, 2/ Status");
    io::stdin().read_line(&mut choice).expect("Failed to read line");
    let my_intchoice: i32 = choice.trim().parse().unwrap();
    match my_intchoice {
        1 => {
            println!("You have chosen to update the description");
            println!("Please enter the new description:");
            let mut new_description = String::new();
            io::stdin().read_line(&mut new_description).expect("Failed to read line");
            print!("Your new description is: {}", new_description);
            let confirmation = confirmation();
            if !confirmation {
                println!("Description update cancelled. Returning to task menu.");
                task_menu(appdata);
                return;
            }
            mytask.update_description(new_description.trim().to_string());
        },
        2 => {
            println!("You have chosen to update the state");
            let confirmation = confirmation();
            if !confirmation {
                println!("State update cancelled. Returning to task menu.");
                task_menu(appdata);
                return;
            }
            mytask.update_state();
        },
        _ => {
            println!("Invalid choice. Please enter a valid number : 1 or 2.");
            task_menu(appdata); // Call the menu function again for a valid choice
        }
    }
}



// iNTEGRATE A LOOP
pub fn task_menu(appdata : &mut Appdata){
    loop {
        appdata.save_json().expect("Failed to save data"); // Save the data to a JSON file after each action
        println!("You are in the task menu");
        println!("Please choose your action:");
        println!("1/ New Task , 2/ Delete a task, 3/ Update a task, 4/ Display a task, 5/ Archive a task, 0/ Return to home");
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read line");
        let my_intchoice: i32 = match choice.trim().parse(){
             Ok(n) => n,
            Err(_) => {
            println!("Invalid input. Please enter a number.");
            continue; // <-- retourne au menu
            }
        };
        
        match my_intchoice {
            1 => {
                // New Task
                println!("You have chosen to create a new task");
                new_task(appdata);
    
            },
            2 => {
                // Delete a task
                println!("You have chosen to delete a task");
                let mut choice_list = appdata.choose_list();
                choice_list.delete_task();
            },
            3 => {
                // Update a task
                println!("You have chosen to update a task");
                // Call the update task function 
                update_task(appdata);
               
            },
            4 => {
                // Display a task
                println!("You have chosen to display a task");
                let my_task = get_task(appdata);
                my_task.displays();
                
            },
            5 => {
                // Archive a task
                println!("You have chosen to archive a task");
                let mut my_task = get_task(appdata);
                my_task.archive();
                // Call the archive task function
                   
            },
            0 => {
                // Return to home
                println!("Returning to home menu");
                return;            
            },
            _ => {
                eprintln!("Invalid choice. Please enter a valid number : 0, 1, 2, 3, 4 or 5.");
                continue; // Call the menu function again for a valid choice
            }
        }
        
        default_menu(appdata);
    }

}