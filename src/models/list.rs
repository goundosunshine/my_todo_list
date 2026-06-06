use super::task::Task;
use colored::*;
use chrono:: Local;
use std::{ io};
use serde::{Serialize, Deserialize};

/** List struct for the task. It allow the user to group task together */
#[derive( Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct List{
    pub id: String,
    pub name : String, 
    pub date : chrono::NaiveDateTime, 
    pub order : i32,
    pub task : Vec<Task>,
    pub number_of_task : i32,
    pub last_modification : chrono::NaiveDateTime,

}

/** Implementation for List
 
 * Create a default list with the name "Default list" and the current date for all the tasks 
 * Delete a task from the list with the description, the state, the priority and the date
 * Add a task to the list with the description, the state, the priority and the date
*/

impl Default for List {
     fn default() -> Self {
        List {
            id: "L0".into(), // Generate a unique ID for the list
            name: String::from("Default list"),
            date: Local::now().naive_local(),
            order: 0,
            task: Vec::new(), //Initilize the task vector as empty
            number_of_task: 0,
            last_modification: Local::now().naive_local(),
        }
    }
}

impl List {

    // Verify that the id of the task exist in the list
    pub fn exist_id_task(&self, id: &str) -> bool {
        self.task.iter().any(|t| t.id == id)
    }

    pub fn get_number_of_task(&self) -> usize {
        self.task.len()
    }

    pub fn add_task(&mut self, the_task: Task){
        println!("You are adding a new task to the list {}", self.name);
        let my_task = the_task.clone();
        let name_task = the_task.id; 
        self.task.push(my_task);    // Vérifiez que j'ai toujours my_task id, il a été borrow au dessus 
        self.last_modification = Local::now().naive_local();
        println!("The task {} has been add",name_task );
    }

    pub fn display_alltask(&self){
        println!("You are displaying all the task of the list {}", self.name);
       for (index, task) in self.task.iter().enumerate() {
             println!(" Index{}:", index);   // affiche l’indice
            task.displays();          // affiche la task
        }
    }

    pub fn get_task(&self, choice_index: usize) -> Result<Task, String> {
    if choice_index < self.task.len() {
        Ok(self.task[choice_index].clone())
    } else {
        Err(format!(" Task with index {} not found. Choice a valid index.", choice_index))
    }
}

    pub fn choose_task(&self) -> Task {
        self.display_alltask();
        println!("You are choosing a task from the list {}", self.name);
        println!("Please enter the index of the task you want to choose:");
        let mut input = String::new(); // 1. Create a mutable empty string

        io::stdin()
            .read_line(&mut input) // 2. Read user input into the string
            .expect("Failed to read line"); // 3. Handle potential errors

        let choice_index: usize = input.trim().parse().expect("Failed to parse index");
       match self.get_task(choice_index) {
            Ok(task) => return task.clone(),
            Err(e) => {
                println!("{}", e);
                return self.choose_task(); // retry propre
            }
        }

            
    }


    pub fn delete_task(&mut self) {
        let mytask = self.choose_task();
        let id = mytask.id;
        println!("You are deleting a task from the list {}", self.name);
        self.task.retain(|t| t.id != id); // Remove the task with the given ID from the task vector A ETUDIER 
        self.last_modification = Local::now().naive_local();
    }


    // Display the element of the list 
    pub fn display_list(&self) {
        println!("Id: {}", self.id.blue());
        println!("List: {}", self.name);
        println!("Date: {}", self.date);
        println!("Number of tasks: {}", self.get_number_of_task());
        println!("Last modification: {}", self.last_modification);
        for task in &self.task {
            task.displays();
        }
    }


}