use serde_derive::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct Student {
    name: String,
    phone: String,
    age: u32,
}
fn main() {
    let content1 = fs::read_to_string("./src/student1.json").unwrap();
    let content2 = fs::read_to_string("./src/student2.json").unwrap();
    let content3 = fs::read_to_string("./src/student3.json").unwrap();
    let content4 = fs::read_to_string("./src/student4.json").unwrap();

    let p1: Student = serde_json::from_str(&content1).unwrap();
    let p2: Student = serde_json::from_str(&content2).unwrap();
    let p3: Student = serde_json::from_str(&content3).unwrap();
    let p4: Student = serde_json::from_str(&content4).unwrap();

    if p1.age > p2.age && p1.age > p3.age && p1.age > p4.age {
        println!(
            "{} is the oldest and the phone number is {}",
            p1.name, p1.phone
        );
    } else if p2.age > p1.age && p2.age > p3.age && p2.age > p4.age {
        println!(
            "{} is the oldest and the phone number is {}",
            p2.name, p2.phone
        );
    } else if p3.age > p1.age && p3.age > p2.age && p3.age > p4.age {
        println!(
            "{} is the oldest and the phone number is {}",
            p3.name, p3.phone
        );
    } else {
        println!("{} is the oldest", p4.name);
    }

    if p1.age < p2.age && p1.age < p3.age && p1.age < p4.age {
        println!(
            "{} is the youngest and the phone number is {}",
            p1.name, p1.phone
        );
    } else if p2.age < p1.age && p2.age < p3.age && p2.age < p4.age {
        println!(
            "{} is the youngest and the phone number is {}",
            p2.name, p2.phone
        );
    } else if p3.age < p1.age && p3.age < p2.age && p3.age < p4.age {
        println!(
            "{} is the youngest and the phone number is {}",
            p3.name, p3.phone
        );
    } else {
        println!(
            "{} is the youngest and the phone number is {}",
            p4.name, p4.phone
        );
    }
}
