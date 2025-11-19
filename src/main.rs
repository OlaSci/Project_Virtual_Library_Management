
use serde::{Deserialize, Serialize};
mod library;
use serde_json::from_reader; 
use std::fs::File;
use serde_json::to_writer_pretty;
use std::io;
use std::path::Path;

// General Description:
// Students are required to develop a modular system to manage a virtual library.
// The system should allow adding, removing, searching, and listing books.
// Book, user, and loan data should be stored in a JSON file. The activity should be organized into separate modules for different functionalities.

// Objective:
// The project aims at data manipulation and proper code structuring using modules, applying best practices for error handling with match and if let.




fn main() {
    library::run();
    // let test = "Ceci est un test";
    // let teste:Vec<&str> = test.split_whitespace().collect();
    // for i in 0..teste.len() {println!("{:?}", teste[i]);}
    // println!("{:?}", teste.len());
    
}

// #[test]

// fn test_add_book() {
//     let book = library::add_book(
//         "The Rust Book".to_string(),
//         "Steve Klabnik".to_string(),
//         2018,
//         "001".to_string(),
//         "Available".to_string(),
//     );
//     assert_eq!(book.title, "The Rust Book");
//     assert_eq!(book.author, "Steve Klabnik");
//     assert_eq!(book.pub_year, 2018);
//     assert_eq!(book.id, "001");
//     assert_eq!(book.status, "Available");
// }
















// // #[derive(Serialize, Deserialize, Debug)]

// // struct InfoAnimal {
// //     tipo: String,
// //     nome: String
// // }

// // fn read_input() -> String { // Function to read what the user put in the terminal
// //     let mut input = String::new();
// //     io::stdin().read_line(&mut input).expect("Failed to read input");
// //     input.trim().to_string()
// // }

// // fn save_json(path: &str, animals: &Vec<InfoAnimal>) { // Function to update/create the JSON file with the modified animals vector
// //     let file = File::create(path).expect("Error in creating file");
// //     to_writer_pretty(&file, &animals).expect("Error in writing to JSON");
// // }

// // fn get_json(path: &str) -> Vec<InfoAnimal> { // Function to download the content of the JSON file in the animals vector tu update the vector
// //     if Path::new(path).exists() {
// //         let file = File::open(path).expect("Error in opening file");

// //         let ani: Vec<InfoAnimal> = match from_reader(file) {
// //             Ok(data) => data,
// //             Err(_) => {
// //                 println!("Json file is empty/not valid currently, creating all new elements"); // If the JSON file has never been used
// //                 Vec::new()
// //             }
// //         };
// //         ani
// //     } else {
// //         Vec::new() // If the JSON file does not exist at the beginning, the vector is empty
// //     }
// // }


// // fn main() {
// //     println!("Hellow world !");
//     // let path = "ANIMALS.json";
//     // let mut db: Vec<InfoAnimal>;
//     // loop {
//     //     println!("\n1.List animals \n2.Add animal \n3.Edit animal \n4.Delete animal \n5.Exit \nPlease choose an option");
//     //     let input = read_input();

//     //     if input == "5" { // Option 5 : we quit the algorithm
//     //         println!("\nThank you for everything, goodbye !\n");
//     //         break;
//     //     }
        
//     //     else if input == "1" { // Option 1 : we display the animals in the Zoo
//     //         db = get_json(path); // We update the animals vector

//     //         if db.len() == 0 {
//     //             println!("There is no animal in the zoo"); // If there is no animal in the zoo
//     //         }

//     //         else {
//     //             for i in 0..db.len() { // We display information about each animal
//     //                 println!("The animal of the index {} is a {} called {}", i, db[i].tipo, db[i].nome);
//     //             }
//     //         }
//     //     }

//     //     else if input == "2" { // Option 2 : we add animals in the zoo
//     //         db = get_json(path); // We update the animals vector

//     //         println!("Put the name of the animal :");
//     //         let name_animal = read_input();
//     //         println!("Put the type of the animal :");
//     //         let type_animal = read_input();

//     //         let new_animal = name_animal.clone();
//     //         let new_type = type_animal.clone();

//     //         db.push(InfoAnimal{tipo: type_animal, nome: name_animal});

//     //         save_json(path, &db); // We update the json file

//     //         println!("The {} called {} has been added", new_type, new_animal);

//     //     }

//     //     else if input == "3" { // Option 3 : we edit animals in the zoo
//     //         db = get_json(path); // We update the animals vector

//     //         if db.len() == 0 {
//     //             println!("There is no animal in the zoo");
//     //         }

//     //         else {
//     //             println!("Write the index of the animal you want to edit :"); 
//     //             let x: Result<usize, std::num::ParseIntError> = read_input().parse();
//     //             match x {
//     //                 Ok(index) => { // If the index is really a positive number
//     //                     if index >= db.len() { // No need to check index < 0 because of usize type
//     //                         println!("Please enter an index between 0 and {}", db.len()-1);
//     //                     }
//     //                     else {
//     //                         println!("Please write the new name of the animal :");
//     //                         let new_name = read_input();
                
//     //                         println!("Please write the new type of the animal :");
//     //                         let new_type = read_input();

//     //                         let previous_name = db[index].nome.clone();
//     //                         let previous_type = db[index].tipo.clone();
                
//     //                         db[index as usize].nome = new_name;
//     //                         db[index as usize].tipo = new_type;

//     //                         save_json(path, &db); // We update the json file

//     //                         println!("The animal of the index {} that was a {} called {} has been modified into a {} called {}", index, previous_type, previous_name, db[index].tipo, db[index].nome);
//     //                     }
//     //                 },
//     //                 Err(e) => {println!("Give a good index please : {}", e)}
//     //             }
//     //         }
//     //     }

//     //     else if input == "4" { // Option 4 : we delete animals in the zoo
//     //         db = get_json(path); // We update the animals vector

//     //         if db.len() == 0 {
//     //             println!("There is no animal in the zoo");
//     //         }

//     //         else {
//     //             println!("Write the index of the animal you want to be deleted :");
//     //             // let index: usize = read_input().parse().expect("Please enter a valid number"); // If it is a String/Neg nb : PROBLEM
//     //             let x: Result<usize, std::num::ParseIntError> = read_input().parse();
//     //             match x {
//     //                 Ok(index) => { // If the index is really a positive number
//     //                     if index >= db.len() { // No need to check index < 0 because of usize type
//     //                         println!("Please enter an index between 0 and {}", db.len()-1);
//     //                     }
//     //                     else {
//     //                         let previous_name = db[index].nome.clone();
//     //                         let previous_type = db[index].tipo.clone();
                            
//     //                         db.remove(index);

//     //                         save_json(path, &db);// We update the json file

//     //                         println!("The animal of the index {} that was a {} called {} has been deleted", index, previous_type, previous_name);

//     //                     }
//     //                 },
//     //                 Err(e) => {println!("Give a good index please : {}", e)}
//     //             }
//     //         }
//     //     }    

//     //     else {
//     //         println!("You did not enter a number between 1 and 5, please try again"); // If we put something else
//     //     }
//     // }
// // }


