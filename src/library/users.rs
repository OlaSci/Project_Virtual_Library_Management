use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use crate::library::read_input;

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[derive(Clone)]
pub struct User {
    pub name: String,
    pub id: String,
}

impl User {
    pub fn get_title(&self) -> String {
        let info = self.name.clone();
        info
    }
}

pub fn User_listing(users: &mut Vec<User>) { // List the users
    for user in users {
        println!("{:?}", user);
    }
}

pub fn User_registration(users: &mut Vec<User>) -> &mut Vec<User> { // Register a user
    println!("Enter the name of the new user :");
    let new_name = read_input();
    println!("Enter the ID of the new user :");
    let new_id = read_input();
    let name_cloned = new_name.clone();
    let id_cloned = new_id.clone();
    users.push(User{name: new_name, id: new_id});
    println!("The user called {} with the id {} has been added", name_cloned, id_cloned);
    users
}

pub fn User_search(users: &mut Vec<User>, us_id: String) -> Option<&mut User> { // Search for a user
    for user in users.iter_mut() {
        if user.id == us_id {
            return Some(user); 
        }
    }
    println!("The user has not been found");
    None
}

#[test]

fn TEST_user_listing() { // We have to look at the terminal
    let mut users: Vec<User> = Vec::new();
    users.push(User {
        name: "Alice".to_string(),
        id: "1".to_string(),
    });
    users.push(User {
        name: "Bob".to_string(),
        id: "2".to_string(),
    });

    User_listing(&mut users);
}

#[test]

fn test_UserSearchName_found() {
    let mut users: Vec<User> = Vec::new();
    users.push(User {
        name: "Alice".to_string(),
        id: "1".to_string(),
    });
    users.push(User {
        name: "Bob".to_string(),
        id: "2".to_string(),
    });

    // Search for a user by ID
    let found_user = User_search(&mut users, "1".to_string()); // Search for Alice

    assert!(found_user.is_some()); // Ensure the result is Some
    assert_eq!(found_user.unwrap().name, "Alice"); // Check the name of the found user
}

#[test]

fn test_UserSearchName_notfound() {
    let mut users: Vec<User> = Vec::new();
    users.push(User {
        name: "Alice".to_string(),
        id: "1".to_string(),
    });
    users.push(User {
        name: "Bob".to_string(),
        id: "2".to_string(),
    });

    let found_user = User_search(&mut users, "3".to_string()); // Search for a non-existent user ID
    assert!(found_user.is_none()); // None result
}


#[test]
fn test_user_registration() { // We keep the same structure than the original function
    let mut users: Vec<User> = Vec::new();
    users.push(User {
        name: "Bob".to_string(),
        id: "2".to_string(),
    });

    let new_name = "Alice".to_string();
    let new_id = "1".to_string();
    User_registration(&mut users); 

    assert_eq!(users.len(), 1); // User has been added
    assert_eq!(users[0].name, new_name); // Name is Alice
    assert_eq!(users[0].id, new_id); // ID is 1
    assert_eq!(users[users.len()-1], User {name: "Alice".to_string(),id: "1".to_string()});
}