VIRTUAL LIBRARY MANAGEMENT SYSTEM (RUST)
==================================================

DESCRIPTION
This project is a command-line interface (CLI) application developed in Rust.
It is designed to manage a virtual library using a modular architecture. 
All data (books, users, loans) is automatically saved and loaded from a 'library.json' file.

FEATURES
- Book Management: Add, remove, search (by ID or Title), list all books, and change status.
- User Management: Register new users and search by ID.
- Loan Management: Create new loans, list all loans, and search loans by user, book, or date.
- Late Returns: Functionality to identify and list overdue loans.
- Data Persistence: Automatic saving/loading using JSON serialization.

PREREQUISITES
- Rust and Cargo must be installed on your machine.

HOW TO RUN
1. Open a terminal in the project directory.
2. Run the application:
   cargo run

3. To run the included unit tests:
   cargo test

PROJECT STRUCTURE
- src/main.rs: Main entry point and user interface loop.
- src/library.rs: Core logic and file I/O (Input/Output).
- src/books.rs: Module handling book operations.
- src/users.rs: Module handling user operations.
- src/loan.rs: Module handling loan operations.
- library.json: Data file (created automatically if missing).

TECHNOLOGIES
- Language: Rust
- Dependencies: Serde, Serde_JSON (for data serialization)

==================================================
Project developed by Alexandra Boukhtouche