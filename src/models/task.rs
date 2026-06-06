use nanoid::nanoid;
use chrono::Local;
use std::io;
use::serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum State {
    Start, 
    Finish, 
    Progress, 
    Archive, 
    Bug, 
    Create
}


/** Task struct for the task. It allow the user to create a task with a description, a state, a priority and a date 
 * Amelioration : Add a priority for the task and a date for the task
 * Implementation for Task
 * Create a task with the description, the state, the priority and the date
 * Delete a task with the description, the state, the priority and the date
 * Update a task with the description, the state, the priority and the date
 * Display a task with the description, the state, the priority and the date
 * Archive a task with the description, the state, the priority and the date ( send it to archive list )
*/


#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task{
    pub id : String,
    pub description : String,
    pub state: State, 
    //prioriry : Priority,
    pub date : chrono::NaiveDateTime,
    pub last_modification : chrono::NaiveDateTime,

}
// ID UNIQUZE POUR CHAQUE TASK
impl Task {
    pub fn new() -> Result<Task, std::io::Error> {

        println!("You are creating a new task. Please enter the description of your task:");
        let mut description = String::new();
        io::stdin().read_line(&mut description)?;
        Ok(Task {
            id:     nanoid!(8), // Default ID when creating a task - Random or depending of the number of task in a list
            description,
            state: State::Create, // Default state when creating a task
            date: Local::now().naive_local(), // Set the date to the current date and time
            last_modification: Local::now().naive_local(), // Set the last modification date to the current date and time
        })
    }
    
    pub fn choose_state() -> State {
        loop{
        // Add a loop to ensure the user enters a valid choice
            println!("Please choose the state of your task:");
            println!("1/ Start, 2/ Finish, 3/ Progress, 4/ Archive, 5/ Bug");
            let mut choice = String::new();
            if let Err(_) = io::stdin().read_line(&mut choice) {
                eprintln!("Failed to read line. Please try again.");
                continue; // Call the function again for a valid choice
            }

            let my_intchoice: i32 = match choice.trim().parse() {
                    Ok(n) => n, 
                    Err(_) => {
                        eprintln!("Invalid input. Please enter a number.");
                        continue;// Call the function again for a valid choice
                    }
            };
            
            match my_intchoice {
                1 => return State::Start,
                2 => return State::Finish,
                3 => return State::Progress,
                4 => return State::Archive,
                5 => return State::Bug,
                _ => {
                    eprintln!("Invalid choice. Please enter a valid number : 1, 2, 3, 4 or 5.");
                    continue;
                }
            }
        }

    }

    pub fn update_state(&mut self) {
        self.state = Task::choose_state();
        self.last_modification = Local::now().naive_local();
    }

    pub fn update_description(&mut self, new_description: String) {
        self.description = new_description;
        self.last_modification = Local::now().naive_local();
    }

    pub fn displays(&self) {
        println!("Id: {}",self.id);
        println!("Task: {}", self.description);
        println!("State: {:?}", self.state);
        println!("Date: {}", self.date);
        println!("Last Modification: {}", self.last_modification);
    }

    pub fn archive(&mut self) {
        self.state = State::Archive; // Set the state to Archive when deleting a task
        self.date = Local::now().naive_local(); // Update the date to the current date and time
        self.last_modification = Local::now().naive_local(); // Update the last modification date to the current date and time
    }
    
}




