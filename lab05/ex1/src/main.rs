use std::fs;

fn main() {
    let s = fs::read_to_string("./src/student.txt").unwrap();
    let mut oldest_age: u32 = 0;
    let mut youngest_age: u32 = 0;
    let mut oldest_name: String = String::new();
    let mut youngest_name: String = String::new();
    let mut oldest_phone: String = String::new();
    let mut youngest_phone: String = String::new();

    for line in s.lines() {
        let mut data = line.split(',');
        if let (Some(name), Some(phone), Some(age_str)) = (data.next(), data.next(), data.next()) {
            let age = age_str.trim().parse::<u32>().unwrap();

            if age > oldest_age {
                oldest_age = age;
                oldest_name = name.trim().to_string();
                oldest_phone = phone.trim().to_string();
            }

            if age < youngest_age || youngest_age == 0 {
                youngest_age = age;
                youngest_name = name.trim().to_string();
                youngest_phone = phone.trim().to_string();
            }
        }
    }

    if !oldest_name.is_empty() {
        println!(
            "{} is the oldest and the phone number is {}",
            oldest_name, oldest_phone
        );
    }

    if !youngest_name.is_empty() {
        println!(
            "{} is the youngest and the phone number is {}",
            youngest_name, youngest_phone
        );
    }
}
