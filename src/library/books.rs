use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use crate::library::read_input;

#[derive(Serialize, Deserialize, Debug)]
#[derive(Clone)]

pub struct Book {
    pub title: String,
    pub author: String,
    pub pub_year: i32,
    pub id: String,
    pub status: String
}

impl Book {
    // Implementing the getters 
    pub fn get_title(&self) -> String {
        let info = self.title.clone();
        info
    }
    pub fn get_author(&self) -> String {
        let info = self.author.clone();
        info
    }
    pub fn get_year(&self) -> i32 {
        let info = self.pub_year.clone();
        info
    }
    pub fn get_id(&self) -> String {
        let info = self.id.clone();
        info
    }

    pub fn clone(&self) -> Book {
        let new_book = Book{title: self.title.clone(), author: self.author.clone(), pub_year: self.pub_year.clone(), id: self.id.clone(), status: self.status.clone()};
        new_book
    }

}


pub fn Book_registration(books: &mut Vec<Book>) -> &mut Vec<Book>{ // Register a book
    println!("Book title :");
    let book_title = read_input();
    println!("Book author :");
    let book_author = read_input();
    println!("Book authentication code :");
    let book_auth_code = read_input();
    println!("Book status : (Available or Reserved)");
    let book_stat = read_input();
    println!("Book publication year :");
    let x: Result<i32, std::num::ParseIntError> = read_input().parse();
    match x {
        Ok(book_pub_year) => { // If the year given is effectively a number
            if book_stat=="Reserved".to_string() || book_stat=="Available".to_string() {
                let book = Book {
                    title: book_title,
                    author: book_author,
                    pub_year: book_pub_year,
                    id: book_auth_code,
                    status: book_stat
                };
                books.push(book);
                println!("The book has been added");
            }
            else {
                println!("The status is incorrect, the book has not been added")
            };
        },
        Err(e) => {println!("The publication year is incorrect, the book has not been added : {}", e)}
        }
    books
}

pub fn Book_removal(book: &mut Vec<Book>) -> &mut Vec<Book> { // Remove a book
    println!("Enter the id of the book you want to remove :");
    let auth_code = read_input();
    let mut found = false;
    let mut i = 0;
    while i<book.len() && found == false {
        if book[i].get_id() == auth_code { 
            let new_book: Book = book[i].clone(); // Clone has been implemented
            book.remove(i);
            found = true;
            println!("The book entitled {} written by {} in {} with the code {} has correctly been deleted", new_book.get_title(), new_book.get_author(), new_book.get_year(), new_book.get_id());
        }
        i+=1;
    }

    if found == false {
        println!("The book has not been found, please try again");
    }
    book
}

pub fn Book_search(books: &mut Vec<Book>) -> Option<&mut Book> { // Search a book
    println!("What is the ID of the book you need ?");
    let book_id = read_input();
    for book in books.iter_mut() {
        if book.id == book_id {
            return Some(book); 
        }
    }
    println!("The book has not been found");
    None
}

pub fn Book_search_id(books: &mut Vec<Book>, book_id: String) -> Option<&mut Book> { 
    for book in books.iter_mut() {
        if book.id == book_id {
            return Some(book); 
        }
    }
    println!("The book has not been found");
    None
}

pub fn Book_listing(books: &mut Vec<Book>) {

    for book in books {
        println!("{:?}", book);
    }
}

pub fn Book_change_status(books: &mut Vec<Book>) -> &mut Vec<Book> {
    println!("What is the new status of the book ?");
    let new_status = read_input();
    if new_status == "Reserved" || new_status == "Available" {
        println!("Invalid status, please enter either 'Reserved' or 'Available'.");
        return books;
    }

    match Book_search(books) {
        Some(book) => {
            book.status = new_status;
            println!("The status of the book '{}' has been updated to '{}'.", book.title, book.status);
        },
        None => {
            println!("Book not found, the status has not been updated.");
        }
    }

    books
}


#[test]

fn test_success_Book_registration() { 
    // Creating a not empty vector
    let mut books: Vec<Book> = Vec::new();
    let title = "1984".to_string();
    let author = "George Orwell".to_string();
    let date = 1949;
    let id = "1".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let mut return_info: String = "".to_string();

    let book_title = "Title".to_string();
    let book_author = "Author".to_string();
    let book_auth_code = "Auth Code".to_string();
    let book_stat = "Reserved".to_string();
    //Publication year
    let pub_year = "1970".to_string();
    let mut pub_year_i32:i32 = 0;
    let x: Result<i32, std::num::ParseIntError> = pub_year.parse();
    match x {
        Ok(book_pub_year) => { // If the year given is effectively a number
            pub_year_i32 = book_pub_year.clone(); // Have the pub_year info in i32 format
            if book_stat=="Reserved".to_string() || book_stat=="Available".to_string() {
                let book = Book {
                    title: book_title,
                    author: book_author,
                    pub_year: book_pub_year,
                    id: book_auth_code,
                    status: book_stat
                };
                books.push(book);
                let text = "The book has been added".to_string();
                return_info.push_str(&text);
            }
            else {
                let text = "The status is incorrect, the book has not been added";
                return_info.push_str(&text);
            };
        },
        Err(e) => {let text = format!("The publication year is incorrect, the book has not been added : {}", e); return_info.push_str(&text);}
    }

    assert_eq!(return_info, "The book has been added".to_string());
    assert_eq!(books[books.len() - 1].get_title(), "Title".to_string());
    assert_eq!(books[books.len() - 1].get_author(), "Author".to_string());
    assert_eq!(books[books.len() - 1].get_year(), 1970);
    assert_eq!(books.len(), 2);
    

}

#[test]

fn test_failure_Book_registration() {
        // INVALID STATUS

        let mut books: Vec<Book> = Vec::new();
        let title = "1984".to_string();
        let author = "George Orwell".to_string();
        let date = 1949;
        let id = "1".to_string();
        let status = "Available".to_string();
        books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});
    
        let mut return_info: String = "".to_string();
    
        let book_title = "Title".to_string();
        let book_author = "Author".to_string();
        let book_auth_code = "Auth Code".to_string();
        let book_stat = "Status".to_string(); // INVALID
        //Publication year
        let pub_year = "1970".to_string();
        let mut pub_year_i32:i32 = 0;
        let x: Result<i32, std::num::ParseIntError> = pub_year.parse();
        match x {
            Ok(book_pub_year) => { // If the year given is effectively a number
                pub_year_i32 = book_pub_year.clone(); // Have the pub_year info in i32 format
                if book_stat=="Reserved".to_string() || book_stat=="Available".to_string() {
                    let book = Book {
                        title: book_title,
                        author: book_author,
                        pub_year: book_pub_year,
                        id: book_auth_code,
                        status: book_stat
                    };
                    books.push(book);
                    let text = "The book has been added".to_string();
                    return_info.push_str(&text);
                }
                else {
                    let text = "The status is incorrect, the book has not been added";
                    return_info.push_str(&text);
                };
            },
            Err(e) => {let text = format!("The publication year is incorrect, the book has not been added : {}", e); return_info.push_str(&text);}
        }
    
        assert_eq!(return_info, "The status is incorrect, the book has not been added".to_string());
        assert_eq!(books.len(), 1); // The book has not been added

        //////////////////
        // INVALID DATE AND STATUS

        
        let mut books: Vec<Book> = Vec::new();
        let title = "1984".to_string();
        let author = "George Orwell".to_string();
        let date = 1949;
        let id = "1".to_string();
        let status = "Available".to_string();
        books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});
    
        let mut return_info: String = "".to_string();
    
        let book_title = "Title".to_string();
        let book_author = "Author".to_string();
        let book_auth_code = "Auth Code".to_string();
        let book_stat = "Status".to_string(); // INVALID
        //Publication year
        let pub_year = "4aelrkj".to_string();
        let mut pub_year_i32:i32 = 0;
        let x: Result<i32, std::num::ParseIntError> = pub_year.parse();
        match x {
            Ok(book_pub_year) => { // If the year given is effectively a number
                pub_year_i32 = book_pub_year.clone(); // Have the pub_year info in i32 format
                if book_stat=="Reserved".to_string() || book_stat=="Available".to_string() {
                    let book = Book {
                        title: book_title,
                        author: book_author,
                        pub_year: book_pub_year,
                        id: book_auth_code,
                        status: book_stat
                    };
                    books.push(book);
                    let text = "The book has been added".to_string();
                    return_info.push_str(&text);
                }
                else {
                    let text = "The status is incorrect, the book has not been added";
                    return_info.push_str(&text);
                };
            },
            Err(e) => {let text = format!("The publication year is incorrect, the book has not been added"); return_info.push_str(&text);}
        }
    
        assert_eq!(return_info, "The publication year is incorrect, the book has not been added".to_string());
        assert_eq!(books.len(), 1); // The book has not been added
}

#[test]

fn test_ok_Book_removal() { // Remove a book

    // WHEN THE BOOK EXISTS
    let mut books: Vec<Book> = Vec::new();
    let title = "1984".to_string();
    let author = "George Orwell".to_string();
    let date = 1949;
    let id = "1".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let title = "Hamlet".to_string();
    let author = "William Shakespeare".to_string();
    let date = 1603;
    let id = "2".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let mut return_info: String = "".to_string();


    let auth_code = "1";
    let mut found = false;
    let mut i = 0;
    while i<books.len() && found == false {
        if books[i].get_id() == auth_code { 
            let new_book: Book = books[i].clone(); // Clone has been implemented
            books.remove(i);
            found = true;
            let info = format!("The book entitled {} written by {} in {} with the code {} has correctly been deleted", new_book.get_title(), new_book.get_author(), new_book.get_year(), new_book.get_id());
            return_info.push_str(&info);
        }
        i+=1;
    }

    if found == false {
        let info = format!("The book has not been found, please try again");
        return_info.push_str(&info);
    }
    
    // EVERYTHING IS OK
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].get_title(), "Hamlet");
    assert_eq!(return_info, "The book entitled 1984 written by George Orwell in 1949 with the code 1 has correctly been deleted".to_string()); 

}

#[test]

fn fail_book_removal() {
        // CHANGE OF THE CODE : NOT EXISTANT ONE

    let mut books: Vec<Book> = Vec::new();
    let title = "1984".to_string();
    let author = "George Orwell".to_string();
    let date = 1949;
    let id = "1".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let title = "Hamlet".to_string();
    let author = "William Shakespeare".to_string();
    let date = 1603;
    let id = "2".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let mut return_info: String = "".to_string();

    let auth_code = "3";
    let mut found = false;
    let mut i = 0;
    while i<books.len() && found == false {
        if books[i].get_id() == auth_code { 
            let new_book: Book = books[i].clone(); // Clone has been implemented
            books.remove(i);
            found = true;
            let info = format!("The book entitled {} written by {} in {} with the code {} has correctly been deleted", new_book.get_title(), new_book.get_author(), new_book.get_year(), new_book.get_id());
            return_info.push_str(&info);
        }
        i+=1;
    }

    if found == false {
        let info = format!("The book has not been found, please try again");
        return_info.push_str(&info);
    }


    println!("Taille du book : {:?}", books.len());
    println!("Contenu du 1er élément en terme de title : {:?}", books[0].get_title());

    assert_eq!(books.len(), 2);
    assert_eq!(return_info, "The book has not been found, please try again");   
}

#[test]

fn test_ok_Book_search() { // Search a book
    let mut books: Vec<Book> = Vec::new();
    let title = "1984".to_string();
    let author = "George Orwell".to_string();
    let date = 1949;
    let id = "1".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let title = "Hamlet".to_string();
    let author = "William Shakespeare".to_string();
    let date = 1603;
    let id = "2".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let mut return_info: std::option::Option<&mut Book> = None;

    let book_id = "1";

    for book in books.iter_mut() {
        if book.id == book_id {
            return_info = Some(book); 
        }
    }

    assert!(return_info.is_some());
    assert_eq!(return_info.unwrap().title, "1984");
    
}

#[test]

fn test_fail_book_search() {
    let mut books: Vec<Book> = Vec::new();
    let title = "1984".to_string();
    let author = "George Orwell".to_string();
    let date = 1949;
    let id = "1".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let title = "Hamlet".to_string();
    let author = "William Shakespeare".to_string();
    let date = 1603;
    let id = "2".to_string();
    let status = "Available".to_string();
    books.push(Book{title: title, author: author, pub_year: date, id: id, status: status});

    let mut return_info: std::option::Option<&mut Book> = None;

    let book_id = "3";

    for book in books.iter_mut() {
        if book.id == book_id {
            return_info = Some(book); 
        }
    }


    assert!(return_info.is_none());
}