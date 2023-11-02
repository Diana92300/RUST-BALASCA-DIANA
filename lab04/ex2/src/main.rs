use std::{fs, io};

fn rot13(text: &str) -> Result<String, &'static str> {
    let mut rezultat = String::new();

    for c in text.chars() {
        if c.is_ascii() {
            if c.is_ascii_alphabetic() {
                let shiftare = if c.is_ascii_lowercase() { 97 } else { 65 };
                let rotatie = (((c as u8 - shiftare + 13) % 26) + shiftare) as char;
                rezultat.push(rotatie);
            } else {
                rezultat.push(c);
            }
        } else {
            return Err("Caractere Non-ASCII");
        }
    }

    Ok(rezultat)
}

fn main() -> Result<(), io::Error> {
    let input = fs::read_to_string("src/text.txt")?;

    let rezultat = rot13(&input);
    match rezultat {
        Ok(text) => println!("Rezultat: {}", text),
        Err(err) => eprintln!("Error: {}", err),
    }

    Ok(())
}
