use chrono::Local;
use nanoid::nanoid; 
use super::list::List;
use std::{ io};
use serde::{Serialize, Deserialize};
use std::fs;
use std::io::Write;
/** Appdata struct for the appdata. It allow the user to create an appdata with a name, a date, a list and a number of list
 * Implementation for Appdata
 * Create a list with the name, the date and the number of list
 * Add a list to the appdata
 * Delete a list from the appdata
 * Export a list from the appdata
 * Display all the list in the appdata
 * Display a list in the appdata
*/
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appdata{
    pub name : String, 
    pub date : chrono::NaiveDateTime, 
    pub list : Vec<List>,


}

 impl Default for Appdata {
    fn default() -> Self {
        Appdata {
            name: String::from("My todo list"),
            date: Local::now().naive_local(),
            list: Vec::new(), //Initilize the list vector as empty
        }
    }
}
/** Implementation for Appdata
 * Create a list with the name, the date and the number of list
 * Add a list to the appdata
 * Delete a list from the appdata
 * Export a list from the appdata
 * Display all the list in the appdata
 * Display a list in the appdata
 */
impl Appdata {
    pub fn get_number_of_list(&self) -> usize {
        self.list.len()
    }
    pub fn exist_id_list(&self, id: &str) -> bool {
        self.list.iter().any(|l| l.id == id)
    }

    pub fn add_list(&mut self, list: List) {
        self.list.push(list);
    }  

    fn comfirm_action(&self, action: &str) -> bool {
        println!("Are you sure you want to {}? (y/n)", action);
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        input.trim().to_lowercase() == "y"
    }

    pub fn create_list(&mut self) {
        println!("Enter the name of your list");
        let mut input = String::new(); 

        io::stdin()
            .read_line(&mut input) // 2. Read user input into the string
            .expect("Failed to read line"); // 3. Handle potential errors

        let input = input.trim().to_string(); // Remove whitespace and convert to String

        let order:i32 =self.get_number_of_list() as i32;
        let date = Local::now().naive_local();
        let list = List {
                id: nanoid!(9), // Generate a unique ID for the list
                name: input,
                date: date,
                order: order,
                task: Vec::new(), //Initilize the task vector as empty
                number_of_task: 0,
                last_modification: Local::now().naive_local(),                
        };
        let confirmation =self.comfirm_action("Create a list");
        if !confirmation {
            println!("List creation cancelled. Returning to list menu.");
            return;
        }
    
        println!("We create the list {} it's the {}/{} list", list.name, list.order, self.get_number_of_list());
        self.add_list(list.clone());

    

    }

    

    pub fn delete_list(&mut self) {
        self.display_all_list();
        println!("Enter the id of the list you want to delete");
        let mut input = String::new(); // 1. Create a mutable empty string
        io::stdin()
            .read_line(&mut input) // 2. Read user input into the string
            .expect("Failed to read line"); // 3. Handle potential errors

        if self.exist_id_list(input.trim()) {
            self.list.retain(|l| l.id != input.trim()); // Remove the list with the given ID from the list vector
            println!("The list with id {} has been deleted", input.trim());
        } else {
            println!("The list with id {} does not exist", input.trim());
            self.delete_list(); // Call the delete_list function again for a valid choice
        }

    }

    pub fn display_all_list(&mut self){
       for (index, item) in self.list.iter().enumerate() {
            println!("Index: {}, Name : {:?}, ID: {:?}", index, item.name, item.id);
            }

    }

    pub fn choose_list(&mut self)-> List{
        self.display_all_list();
        let mut my_choice = String::new(); 
        println!("Choose the n° of the list you want");
        // Retourner une list en utilisant seulement un index
        io::stdin().read_line( &mut my_choice).expect("Enter a correct number");
        let choice: usize = my_choice.trim().parse().expect("Please enter a valid number");
        if choice < self.list.len() {
            let selected_list = &mut self.list[choice];
            println!("You have selected the list: {}", selected_list.name);
            return selected_list.clone();
        } else {
            println!("Invalid choice. Default list selected.");
            let default_list = &mut self.list[0];
            return default_list.clone();
        }



    }


    /******************************* JSON************************************************************* */
     pub fn save_json(&self) -> Result<(), std::io::Error> {
        std::fs::create_dir_all("data")?;
        let json = match serde_json::to_string_pretty(&self) {
            Ok(json) => json,
            Err(e) => {
                eprintln!("Failed to serialize AppData: {}", e);
                return Err(std::io::Error::new(std::io::ErrorKind::Other, "Serialization error"));
            }
        };

        std::fs::write("data/appdata.json", json)?;
        Ok(())
    }

    pub fn load_json(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let data = fs::read_to_string(path)?;
        let appdata: Appdata = serde_json::from_str(&data)?;
        Ok(appdata)
    } 

     pub fn emergency_save(&self) -> Result<(), std::io::Error> {
        self.save_json() ;// Call the save_json method to save the data
        std::fs::create_dir_all("data")?;
        let json = serde_json::to_string_pretty(&self)
            .expect("Failed to serialize AppData");

        std::fs::write("data/backup.json", json)?;
        Ok(())
    }

/*    pub fn write_task_json(&self) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(&self).unwrap();
    let mut file = File::create("task.txt")?;
    file.write_all(json.as_bytes())?;
    Ok(())
} */
}