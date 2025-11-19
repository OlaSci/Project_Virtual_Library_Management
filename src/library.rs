use serde::{Serialize, Deserialize};
use std::io;
pub mod books;
pub mod users;
pub mod loan;
use std::path::Path;
use serde_json::from_reader; 
use std::fs::File;
use serde_json::to_writer_pretty;
use books::Book;
use users::User;
use loan::Loan;
use std::fs::remove_file;
use std::fs::read_to_string;

#[derive(Serialize, Deserialize, Debug)]
pub struct LibraryData {
    pub books: Vec<Book>,
    pub users: Vec<User>,
    pub loans: Vec<Loan>
}

fn read_input() -> String { // Function to read what the user put in the terminal
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}


const PATH: &str = "library.json";

pub fn get_library_data() -> LibraryData { // Function to get what is written in the JSON file
    let library_data: LibraryData;

    if Path::new(PATH).exists() { // Create the JSON if it does not exist
        let file = File::open(PATH).expect("Error in opening file");
        library_data = match from_reader(file) {
            Ok(data) => data,
            Err(_) => {
                println!("Json file is empty/not valid currently, creating all new elements"); 
                LibraryData {
                    books: Vec::new(),
                    users: Vec::new(),
                    loans: Vec::new(),
                }
            }
        };
    } else {
        
        library_data = LibraryData {
            books: Vec::new(),
            users: Vec::new(),
            loans: Vec::new(),
        };
    }

    library_data 
}
    

pub fn save_library(data: &LibraryData) { // Writing in the JSON when finished
    let file = File::create(PATH).expect("Error in creating file");
    to_writer_pretty(file, data).expect("Error in writing in the JSON file");
}

pub fn BookSearchTitle(id: String) -> String {
    let mut books = get_library_data().books;
    let book_searched = books::Book_search_id(&mut books, id);
    match book_searched {
        Some(book) => book.get_title(),
        None => "Book not found".to_string(),
    }
}

pub fn UserSearchName(id: String) -> String {
    let mut users = get_library_data().users;
    let user_searched = users::User_search(&mut users, id);
    match user_searched {
        Some(user) => user.get_title(),
        None => "User not found".to_string(),
    }
}

pub fn run() {
    loop {
        println!("\n");
        println!("Welcome to the virtual library!");
        println!("1. Add a book");
        println!("2. Remove a book");
        println!("3. Search for a book");
        println!("4. List the books");
        println!("5. Change the status of a book");
        println!("6. Register a user");
        println!("7. List all loans");
        println!("8. Search loans by user ID");
        println!("9. Search loans by book ID");
        println!("10. Search loans by date");
        println!("11. Search late loans");
        println!("12. Add new loan");
        println!("13. List everything");
        println!("0. Exit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Échec de la lecture de l'entrée");
        let choice: i32 = choice.trim().parse().expect("Veuillez entrer un nombre valide");

        let mut data = get_library_data();
        match choice {
            1 => {
                let data_books_updated = books::Book_registration(&mut data.books);
                let data_updated = LibraryData {
                    books: data_books_updated.clone(), 
                    users: data.users.clone(),
                    loans: data.loans.clone()
                };
                save_library(&data_updated);
            }
            2 => {
                let data_books_updated = books::Book_removal(&mut data.books);
                let data_updated = LibraryData {
                    books: data_books_updated.clone(), 
                    users: data.users.clone(),
                    loans: data.loans.clone()
                };
                save_library(&data_updated);
            }
            3 => {
                books::Book_search(&mut data.books);
            }
            4 => {
                books::Book_listing(&mut data.books);
            }
            5 => {
                let data_books_updated = books::Book_change_status(&mut data.books);
                let data_updated = LibraryData {
                    books: data_books_updated.clone(), 
                    users: data.users.clone(),
                    loans: data.loans.clone()
                };
                save_library(&data_updated);
            }
            6 => {
                let data_users_updated = users::User_registration(&mut data.users);
                let data_updated = LibraryData {
                    books: data.books.clone(), 
                    users: data_users_updated.clone(),
                    loans: data.loans.clone()
                };
                save_library(&data_updated);
            }
            7 => {
                loan::Loan_List(&data.loans);
            }
            8 => {
                loan::Loan_User_Listing(&mut data.loans);
            }
            9 => {
                loan::Loan_Search_By_Book(&data.loans);
            }
            10 => {
                loan::Loan_Search_By_Date(&data.loans);
            }
            11 => loan::Loan_Search_Late(&data.loans),
            12 => {
                let data_loan_updated = loan::New_loan(&mut data.loans);
                let data_updated = LibraryData {
                    books: data.books.clone(), 
                    users: data.users.clone(),
                    loans: data_loan_updated.clone()
                };
                save_library(&data_updated);
            }
            13 => {
                books::Book_listing(& mut data.books);
                users::User_listing(& mut data.users);
                loan::Loan_List(& mut data.loans);
            }
            0 => break,
            _ => println!("Invalid choice, try again"),
        }
    }
    println!("Thank you for everything and see you next time !");
}






#[test]
fn test_get_library_data_non_empty() {
    // JSON file NOT empty
    let data = get_library_data();

    assert!(!data.books.is_empty(), "Books should not be empty");
    assert!(!data.users.is_empty(), "Users should not be empty");
    assert!(!data.loans.is_empty(), "Loans should not be empty");
}

#[test]
fn test_book_search_title_found() {
    let book_id = "RAB123".to_string(); 
    
    // We can obtain the title because the book exists
    let title = BookSearchTitle(book_id);
    
    assert_eq!(title, "Gargantua".to_string()); 
}

#[test]
fn test_user_search_name_found() {
    let user_id = "Alex45".to_string();
    
    //We can obtain the name because the user exists
    let name = UserSearchName(user_id);
    
    assert_eq!(name, "Alex".to_string()); 
}

#[test]
fn test_save_library_non_empty() {

    let mut library_data = get_library_data();
    
    let new_book = Book {
        title: "Brave New World".to_string(),
        author: "Aldous Huxley".to_string(),
        pub_year: 1932,
        id: "3".to_string(),
        status: "Available".to_string(),
    };
    
    library_data.books.push(new_book);
    
    save_library(&library_data);

    let updated_data = get_library_data();

    assert_eq!(updated_data.books[0].id, "RAB123");
    assert_eq!(updated_data.books[updated_data.books.len()-1].id, "3");
    assert_eq!(updated_data.books[updated_data.books.len()-1].title, "Brave New World");

}
