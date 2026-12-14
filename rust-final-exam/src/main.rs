use std::io::{self, Write};

// A blueprint for one student record
struct Student {
    name: String,
    id: String,
    course: String,
}

// Show a message, then read one line typed by the user
fn read_input(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Failed to show the message");

    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    // 0 bytes means the input was closed, so stop the program
    if bytes == 0 {
        std::process::exit(0);
    }

    input.trim().to_string()
}

// Find the position of a student using the Student ID
fn find_student(students: &[Student], id: &str) -> Option<usize> {
    for (index, student) in students.iter().enumerate() {
        if student.id == id {
            return Some(index);
        }
    }
    None
}

fn print_student(student: &Student) {
    println!("Name      : {}", student.name);
    println!("Student ID: {}", student.id);
    println!("Course    : {}", student.course);
}

fn add_student(students: &mut Vec<Student>) {
    println!("\n--- Add Student ---");
    let name = read_input("Enter Name: ");
    let id = read_input("Enter Student ID: ");
    let course = read_input("Enter Course: ");

    if name.is_empty() || id.is_empty() || course.is_empty() {
        println!("Error: All fields are required.");
    } else if find_student(students, &id).is_some() {
        println!("Error: That Student ID already exists.");
    } else {
        students.push(Student { name, id, course });
        println!("Student added successfully!");
    }
}

fn display_students(students: &[Student]) {
    println!("\n--- All Student Records ---");

    if students.is_empty() {
        println!("No records yet.");
        return;
    }

    for (index, student) in students.iter().enumerate() {
        println!("\nRecord #{}", index + 1);
        print_student(student);
    }
}

fn search_student(students: &[Student]) {
    println!("\n--- Search Student ---");
    let id = read_input("Enter Student ID: ");

    match find_student(students, &id) {
        Some(index) => {
            println!("\nStudent found:");
            print_student(&students[index]);
        }
        None => println!("No student found with ID {}.", id),
    }
}

fn main() {
    // All records are stored here while the program runs
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n=== Student Information Management System ===");
        println!("1. Add Student");
        println!("2. Display All Students");
        println!("3. Search Student by ID");
        println!("4. Exit");

        let choice = read_input("Choose an option (1-4): ");

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter 1 to 4."),
        }
    }
}
