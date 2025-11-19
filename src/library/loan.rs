use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use crate::library::read_input;
use crate::library::BookSearchTitle;
use crate::library::UserSearchName;

#[derive(Serialize, Deserialize, Debug)]
#[derive(Clone)]
pub struct Loan { 
    pub user_id: String,
    pub book_id: String,
    pub loan_date: String, // NONE, date (DD MM YYYY)
    pub loan_state: String, // Available, Reserved, Loaned
    pub late: bool
}


pub fn New_loan(loans: &mut Vec<Loan>) -> &mut Vec<Loan> {
    println!("Id of the user :");
    let us_id = read_input();

    let user_name = UserSearchName(us_id.clone());
    if user_name == "User not found" {
        println!("No user found with ID: {}", us_id);
        return loans; 
    }

    println!("Id of the book :");
    let id_book = read_input();

    let book_title = BookSearchTitle(id_book.clone());
    if book_title == "Book not found" {
        println!("No book found with ID: {}", id_book);
        return loans; 
    } else {
        println!("Book found: {}", book_title);
    }

    println!("Loan date : (DD MM (-)YYYY, NONE)");
    let date_loan = read_input();
    if Is_Date_Valid(&date_loan) {
        println!("Loan state : (Available, Reserved, Loaned)");
        let state_loan = read_input();
        
        if state_loan == "Available" || state_loan == "Reserved" || state_loan == "Loaned" {
            println!("Is it late : (true, false)");
            let x: Result<bool, std::str::ParseBoolError> = read_input().parse();
            match x {
                Ok(late_info) => { 
                    loans.push(Loan {
                        user_id: us_id,
                        book_id: id_book,
                        loan_date: date_loan,
                        loan_state: state_loan,
                        late: late_info,
                    });
                },
                Err(e) => {
                    println!("The late information is not correct, the loan has not been added: {}", e)
                }
            }
        } else {
            println!("The loan state is not correct, the loan has not been added");
        }
    } else {
        println!("The date is not correct, the loan has not been added");
    }

    loans
}



pub fn Loan_User_Listing(loans: &mut Vec<Loan>) {
    println!("Enter user ID:");
    let us_id = read_input();
    let mut found = false;

    println!("Listing loans for user {} with ID : {}", UserSearchName(us_id.clone()) ,us_id);
    for loan in loans {
        if loan.user_id == us_id {
            found = true;
            let title = BookSearchTitle(loan.book_id.clone());
            println!(
                "Book : {}, Loan Date: {}",
                title, loan.loan_date
            );
        }
    }

    if found == false {
        println!("No loans found for user ID: {}", us_id);
    }
}

pub fn Loan_List(loans: &Vec<Loan>) {
    if loans.is_empty() {
        println!("No loans available.");
        return;
    }

    println!("Listing all loans:");
    for loan in loans {
        let book_title = BookSearchTitle(loan.book_id.clone());
        println!(
            "User: {}, Book: {}, Loan Date: {}, Loan State: {}, Is Late: {}",
            UserSearchName(loan.user_id.clone()), book_title, loan.loan_date, loan.loan_state, loan.late
        );
    }
}


pub fn Loan_Search_Late(loans: &Vec<Loan>) {
    let mut found = false;

    println!("Listing late loans:");
    for loan in loans {
        if loan.late {
            found = true;
            let book_title = BookSearchTitle(loan.book_id.clone());
            println!(
                "Book: {}, User: {}, Loan Date: {}, Loan State: {}",
                book_title, UserSearchName(loan.user_id.clone()), loan.loan_date, loan.loan_state
            );
        }
    }

    if !found {
        println!("No late loans found.");
    }
}


pub fn Loan_Search_By_Date(loans: &Vec<Loan>) {
    println!("Enter loan date (format: DD MM YYYY) or NONE :");
    let search_date = read_input();
    let mut found = false;
    if search_date == "NONE" || Is_Date_Valid(&search_date) {
        println!("Listing loans for date: {}", search_date);
        for loan in loans {
            if loan.loan_date == search_date {
                found = true;
                let book_title = BookSearchTitle(loan.book_id.clone());
                println!(
                    "Book: {}, User: {}, Loan State: {}, Is Late: {}",
                    book_title, UserSearchName(loan.user_id.clone()), loan.loan_state, loan.late
                );
            }
        }
    
        if !found {
            println!("No loans found for date: {}", search_date);
        }
    }
    else {
        println!("Invalid date");
    }
}

pub fn Loan_Search_By_Book(loans: &Vec<Loan>) {
    println!("Enter book ID:");
    let book_id = read_input();
    let mut found = false;
    let book_title = BookSearchTitle(book_id.clone());
    println!("Listing loans for book ID: {} entitled {}", book_id, book_title);
    for loan in loans {
        if loan.book_id == book_id {
            found = true;
            println!(
                "User: {}, Loan Date: {}, Loan State: {}, Is Late: {}",
                UserSearchName(loan.user_id.clone()), loan.loan_date, loan.loan_state, loan.late
            );
        }
    }

    if !found {
        println!("No loans found for book ID: {}", book_id);
    }
}

fn Is_Date_Valid(date: &str) -> bool {
    let parts: Vec<&str> = date.split_whitespace().collect();
    
    if parts.len() != 3 {
        return false; // There should be exactly 3 parts
    }

    let day = parts[0];
    let month = parts[1];
    let year = parts[2];

    if day.len() != 2 || month.len() != 2 || year.len() < 4 || year.len() > 5 { // The year can be negative for antiquities
        return false;
    }

    let x: Result<u8, std::num::ParseIntError> = day.parse(); // Is the day a number ?
    match x {
        Ok(day_val) => {
            let y: Result<u8, std::num::ParseIntError> = month.parse(); // Is the month a number ?
            match y {
                Ok(month_val) => {
                    let z: Result<i16, std::num::ParseIntError> = year.parse(); // Is the year a number ?
                    match z {
                        Ok(year_val) => {
                             // Year verification
                            if year_val > 2024 {
                                return false;
                            }

                            // Month verification
                            if month_val < 01 || month_val > 12 {
                                println!("Day : {}, Month : {}, Year : {}",day_val, month_val, year_val);
                                return false;
                            }

                            // day verification
                            let max_days = match month_val {
                                01 | 03 | 05 | 07 | 08 | 10 | 12 => 31,
                                04 | 06 | 09 | 11 => 30,
                                2 => if (year_val % 4 == 0 && year_val % 100 != 0) || (year_val % 400 == 0) { 29 } else { 28 },
                                _ => 0,
                            };
                            day_val >= 1 && day_val <= max_days
                        }
                        Err(e) => {
                            println!("The year is not a number : {}", e);
                            false
                        }
                    }
                }
                Err(e) => {
                    println!("The month is not a number : {}", e);
                    false
                }
            }
        }
        Err(e) => {
            println!("The day is not a number : {}", e);
            false
        }
    }

}


#[test]
fn test_new_loan_success() { // COPY OF THE FUNCTION STRUCTURE
    let mut loans: Vec<Loan> = Vec::new();
    let us_id = "1".to_string(); // ID OK
    let id_book = "1".to_string(); // ID book OK
    let date_loan = "01 01 2023".to_string(); // Date OK
    let state_loan = "Available".to_string(); // State OK
    let late_info = "false".to_string(); // WE ALSO VERIFY IF THE MATCH FOR BOOL WORKS

    let user_name = "Alex".to_string(); // We suppose this name has been found
    if user_name == "User not found" {
        println!("No user found with ID: {}", us_id);
    }
    else {
        let x: Result<bool, std::str::ParseBoolError> = late_info.parse();
        match x {
            Ok(late_info) => { 
                loans.push(Loan {
                    user_id: us_id,
                    book_id: id_book,
                    loan_date: date_loan,
                    loan_state: state_loan,
                    late: late_info,
                });
            },
            Err(e) => {
                println!("The late information is not correct, the loan has not been added: {}", e)
            }
    }

    // Testes
    assert_eq!(loans.len(), 1);
    assert_eq!(loans[0].user_id, "1");
    assert_eq!(loans[0].book_id, "1");
    assert_eq!(loans[0].loan_date, "01 01 2023");
    assert_eq!(loans[0].loan_state, "Available");
    assert_eq!(loans[0].late, false);
}
}

#[test]


fn test_new_loan_user_not_found() { // COPY OF THE FUNCTION STRUCTURE
    let mut loans: Vec<Loan> = Vec::new();
    let us_id = "999".to_string(); // ID KO
    let id_book = "1".to_string(); // ID book OK
    let date_loan = "01 01 2023".to_string(); // Date OK
    let state_loan = "oziuehdoalk".to_string(); // KO
    let late_info = "zlkerhli".to_string(); // KO

    // COPY OF THE FUNCTION :

    let user_name = "User not found".to_string(); 

    if user_name == "User not found" {
        println!("No user found with ID: {}", us_id);

    } else {
        // We create only if the user exists
        if state_loan == "Available" || state_loan == "Reserved" || state_loan == "Loaned" {
            let x: Result<bool, std::str::ParseBoolError> = late_info.parse();
            match x {
                Ok(late_info) => {
                    loans.push(Loan {
                        user_id: us_id,
                        book_id: id_book,
                        loan_date: date_loan,
                        loan_state: state_loan,
                        late: late_info,
                    });
                }
                Err(e) => {
                }
            }
        }
        else {
            println!("The loan state is not correct, the loan has not been added");
        }
    }
    /////////////////////////////////////////////////////////////////////////////////////
    // 1ST TEST
    // Verifying the loan had NOT been added
    assert_eq!(loans.len(), 0);

    let us_id = "999".to_string(); // ID KO
    let id_book = "1".to_string(); // ID book OK
    let date_loan = "01 01 2023".to_string(); // Date OK
    let state_loan = "oziuehdoalk".to_string(); // KO
    let late_info = "zlkerhli".to_string(); // KO
    let user_name = "Alex".to_string(); 

    if user_name == "User not found" {
        println!("No user found with ID: {}", us_id);

    } else {
        // We create only if the user exists
        if state_loan == "Available" || state_loan == "Reserved" || state_loan == "Loaned" {
            let x: Result<bool, std::str::ParseBoolError> = late_info.parse();
            match x {
                Ok(late_info) => {
                    loans.push(Loan {
                        user_id: us_id,
                        book_id: id_book,
                        loan_date: date_loan,
                        loan_state: state_loan,
                        late: late_info,
                    });
                }
                Err(e) => {
                }
            }
        }
        else {
            println!("The loan state is not correct, the loan has not been added");
        }
    }
    /////////////////////////////////////////////////////////////////////////////////////
    // 2ND TEST
    // Verifying the loan had NOT been added
    assert_eq!(loans.len(), 0);

    let us_id = "999".to_string(); // ID KO
    let id_book = "1".to_string(); // ID book OK
    let date_loan = "01 01 2023".to_string(); // Date OK
    let state_loan = "Available".to_string();
    let late_info = "zlkerhli".to_string(); // KO
    let user_name = "Alex".to_string(); 

    if user_name == "User not found" {
        println!("No user found with ID: {}", us_id);

    } else {
        // We create only if the user exists
        if state_loan == "Available" || state_loan == "Reserved" || state_loan == "Loaned" {
            let x: Result<bool, std::str::ParseBoolError> = late_info.parse();
            match x {
                Ok(late_info) => {
                    loans.push(Loan {
                        user_id: us_id,
                        book_id: id_book,
                        loan_date: date_loan,
                        loan_state: state_loan,
                        late: late_info,
                    });
                }
                Err(e) => {
                }
            }
        }
        else {
            println!("The loan state is not correct, the loan has not been added");
        }
        
    }
    /////////////////////////////////////////////////////////////////////////////////////
    // 3RD TEST
    // Verifying the loan had NOT been added
    assert_eq!(loans.len(), 0);
}


#[test]

fn test_loan_list() {
    let mut loans: Vec<Loan> = Vec::new();
    let us_id = "1".to_string(); 
    let id_book = "1".to_string(); 
    let date_loan = "01 01 2023".to_string();
    let state_loan = "Available".to_string();
    let late_info = false; 
    loans.push(Loan {
        user_id: us_id,
        book_id: id_book,
        loan_date: date_loan,
        loan_state: state_loan,
        late: late_info,
    });

    let mut return_info: String;
    
    if loans.is_empty() {
        return_info = "No loans available.".to_string(); // What is returned
    }
    else {
        return_info = "Listing all loans:".to_string();
        for loan in loans {
            let book_title = "Title of the book".to_string();
            let user_name = "Name of the user".to_string();
            let loan_info = format!(
                "User: {}, Book: {}, Loan Date: {}, Loan State: {}, Is Late: {}",
                user_name, book_title, loan.loan_date, loan.loan_state, loan.late
            );
            return_info.push_str(&loan_info);
        }
    }
    // Loans is not empty
    assert_eq!(return_info, "Listing all loans:User: Name of the user, Book: Title of the book, Loan Date: 01 01 2023, Loan State: Available, Is Late: false");

}

#[test]
fn test_Loan_Search_Late() { // Same process for the other "search"
    let mut loans: Vec<Loan> = Vec::new();
    let us_id = "1".to_string(); 
    let id_book = "1".to_string(); 
    let date_loan = "01 01 2023".to_string();
    let state_loan = "Available".to_string();
    let late_info = false; 
    loans.push(Loan {
        user_id: us_id,
        book_id: id_book,
        loan_date: date_loan,
        loan_state: state_loan,
        late: late_info,
    });
    loans.push(Loan {
        user_id: "3".to_string(),
        book_id: "3".to_string(),
        loan_date: "10 03 2023".to_string(),
        loan_state: "Reserved".to_string(),
        late: false,
    });

    loans.push(Loan {
        user_id: "4".to_string(),
        book_id: "4".to_string(),
        loan_date: "15 04 2023".to_string(),
        loan_state: "Loaned".to_string(),
        late: true,
    });

    let mut found = false;

    let mut return_info: String;

    return_info = "Listing all loans:".to_string();
    for loan in loans {
        if loan.late {
            found = true;
            let book_title = "Title of the book".to_string();
            let user_name = "Name of the user".to_string();
            let loan_info = format!(
                "Book: {}, User: {}, Loan Date: {}, Loan State: {}",
                book_title, user_name, loan.loan_date, loan.loan_state
            );
            return_info.push_str(&loan_info);
        }
    }

    if !found {
        println!("No late loans found.");
    }

    assert_eq!(return_info, "Listing all loans:Book: Title of the book, User: Name of the user, Loan Date: 15 04 2023, Loan State: Loaned");
}


#[test]
fn test_valid_dates() {
    assert!(Is_Date_Valid("31 12 2023"));  // Last day of the year
    assert!(Is_Date_Valid("29 02 2024"));  
    assert!(Is_Date_Valid("28 02 2023"));  
    assert!(Is_Date_Valid("15 07 1999"));  // Date in the past
    assert!(Is_Date_Valid("01 01 0001"));  // A loooong time ago

    // Negative dates
    assert!(Is_Date_Valid("01 01 -0001"));
    assert!(Is_Date_Valid("15 08 -4500"));
}

#[test]
fn test_invalid_dates() {
    assert!(!Is_Date_Valid("01 01 2025"));  // Future year
    assert!(!Is_Date_Valid("32 01 2024"));  // Too big day
    assert!(!Is_Date_Valid("01 13 2024"));  // Too big month
    assert!(!Is_Date_Valid("00 12 2024"));  // Too small day
    assert!(!Is_Date_Valid("15 00 2024"));  // Too small month
    assert!(!Is_Date_Valid("29 02 2023"));  // Year that should not have 29 february
    assert!(!Is_Date_Valid("31 04 2024"));  // April has max 30 days
    assert!(!Is_Date_Valid("15 05 202"));   // Too short year
    assert!(!Is_Date_Valid("01 01 20245")); // Too long year


    assert!(!Is_Date_Valid("ab cd efgh"));  // Letters
    assert!(!Is_Date_Valid("xx yy zz"));    
    assert!(!Is_Date_Valid("1a 01 2024"));  // Invalid caracter for the day
    assert!(!Is_Date_Valid("01 b1 2024"));  // Invalid caracter for the month
    assert!(!Is_Date_Valid("01 01 abc"));   // Invalid year
    assert!(!Is_Date_Valid("01 01 20z4"));  // Année avec lettre dans la partie année "20z4"
    assert!(!Is_Date_Valid("xx01 2024"));  // Only 2 parts
    assert!(!Is_Date_Valid("abc xyz 2023")); // First part has 3 caracters
}
