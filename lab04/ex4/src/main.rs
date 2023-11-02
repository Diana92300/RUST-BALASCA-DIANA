use std::{fs, io};

fn main() -> Result<(), io::Error> {
    let input = fs::read_to_string("src/hosts.txt")?;
    let mut output = String::new();

    for linie in input.lines() {
        if !linie.starts_with('#') {
            let mut bucati = linie.split_whitespace();
            if let Some(ip) = bucati.next() {
                if let Some(host) = bucati.next() {
                    output += host;
                    output += " => ";
                    output += ip;
                    output += "\n";
                }
            }
        }
    }

    println!("{}", output);

    Ok(())
}
