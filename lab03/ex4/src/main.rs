#[derive(PartialEq, Debug)]
enum Eroare {
    NotASCII,
    NotDigit,
    Not16Digit,
    NotLetter,
    NotPrintable,
}

fn to_uppercase(a: char) -> Result<char, Eroare> {
    if a.is_alphabetic() {
        Ok(a.to_ascii_uppercase())
    } else {
        Err(Eroare::NotLetter)
    }
}

fn to_lowercase(a: char) -> Result<char, Eroare> {
    if a.is_alphabetic() {
        Ok(a.to_ascii_lowercase())
    } else {
        Err(Eroare::NotLetter)
    }
}

fn print_char(a: char) -> Result<(), Eroare> {
    if a.is_ascii() && !a.is_ascii_control() {
        println!("{}", a);
        Ok(())
    } else {
        Err(Eroare::NotPrintable)
    }
}

fn char_to_number(a: char) -> Result<u32, Eroare> {
    if a.is_digit(10) {
        Ok(a.to_digit(10).unwrap())
    } else if a.is_ascii() {
        Err(Eroare::NotDigit)
    } else {
        Err(Eroare::NotASCII)
    }
}

fn char_to_number_hex(a: char) -> Result<u32, Eroare> {
    if a.is_digit(16) {
        Ok(a.to_digit(16).unwrap())
    } else if a.is_ascii() {
        Err(Eroare::Not16Digit)
    } else {
        Err(Eroare::NotASCII)
    }
}

fn print_error(err: Eroare) {
    match err {
        Eroare::NotASCII => println!("Error: Not ASCII"),
        Eroare::NotDigit => println!("Error: Not a Digit"),
        Eroare::Not16Digit => println!("Error: Not a Base16 Digit"),
        Eroare::NotLetter => println!("Error: Not a Letter"),
        Eroare::NotPrintable => println!("Error: Not Printable"),
    }
}

fn main() {
    let litera1 = 'd';

    match to_uppercase(litera1) {
        Ok(upper) => {
            println!("Litera mare: {}", upper);
        }
        Err(err) => {
            print_error(err);
        }
    }

    let litera2 = 'N';

    match to_lowercase(litera2) {
        Ok(lower) => {
            println!("Litera mica: {}", lower);
        }
        Err(err) => {
            print_error(err);
        }
    }

    let cifra_char = '9';
    let hex_digit_char = 'A';

    match char_to_number(cifra_char) {
        Ok(number) => {
            println!("Cifra in numar: {}", number);
        }
        Err(err) => {
            print_error(err);
        }
    }

    match char_to_number_hex(hex_digit_char) {
        Ok(number) => {
            println!("Cifra Hex in cifra: {}", number);
        }
        Err(err) => {
            print_error(err);
        }
    }

    let litera3 = '/';

    match to_uppercase(litera3) {
        Ok(upper) => {
            println!("Litera mare: {}", upper);
        }
        Err(err) => {
            print_error(err);
        }
    }

    let litera4 = 'Ћ';

    match to_uppercase(litera4) {
        Ok(upper) => {
            println!("Litera mare: {}", upper);
        }
        Err(err) => {
            print_error(err);
        }
    }

    let litera5 = '\u{001F}';

    match print_char(litera5) {
        Ok(_) => {
            println!("Caracter printabil");
        }
        Err(err) => {
            print_error(err);
        }
    }
}
