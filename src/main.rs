/* Make a todo list */
/** DO NOT FORGET 
 * Gestion des erreurs.
 * Autoriser trois erreurs avant de exit 
 * Sauvegarde d'urgence
 * JSON pour la sauvegarde et l'exportation
 */


//use std::path::Path;


mod models;
use models::appdata::Appdata;
use models::list::List;

mod menu;
use menu::default_menu::default_menu;

use std::panic; 
use std::sync::{Arc, Mutex};

fn  initialisation() -> Appdata {
    let mut appdata = Appdata::default();
    let default_list = List::default();
    appdata.add_list(default_list);
    appdata
}

fn main() {
    /* INITIALIZATION * dans Arc pour donner accès à tous et Mutex accès exclusif*/
    let appdata = Arc::new(Mutex::new(initialisation()));

    // Clone for the hiook
    let app_clone = appdata.clone();

    // Set up a panic hook to save data on panic
    panic::set_hook(Box::new(move |panic_info| {
        eprintln!("Panic occurred: {:?}", panic_info);

        match app_clone.lock() {
            Ok(app)=> {
                let _ = app.save_json(); // Attempt to save data on panic
                eprintln!("Data saved successfully on panic.");
            }
            Err(e) => {
                eprintln!("Failed to acquire lock for saving data on panic.");
            }
    }}));

    let mut app = appdata.lock().unwrap();

    default_menu(&mut app);

}
