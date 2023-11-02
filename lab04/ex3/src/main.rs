use std::{fs, io};
fn main() -> Result<(), io::Error> {
    let input = fs::read_to_string("src/text.txt")?;

    let p1 = "pt";
    let p2 = "ptr";
    let d = "dl";
    let dn = "dna";
    let mut prop = String::new();
    let mut cuvant = String::new();
    for i in input.chars() {
        if i == ' ' {
            if cuvant == p1 {
                prop += "pentru";
                cuvant.clear();
            } else if cuvant == p2 {
                prop += "pentru";
                cuvant.clear();
            } else if cuvant == dn {
                prop += "doamna";
                cuvant.clear();
            } else if cuvant == d {
                prop += "domnul";
                cuvant.clear();
            } else {
                prop += &cuvant;
                cuvant.clear();
            }
            prop.push(i);
        } else {
            cuvant.push(i);
        }
    }

    println!("{}", prop);

    Ok(())
}
