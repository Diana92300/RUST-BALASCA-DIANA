use std::fs;

fn main() {
    let s = fs::read_to_string("src/text.txt").expect("Failed to read file");
    let mut maxim = 0;
    let mut a = 0;

    for i in s.chars() {
        if i == '\n' {
            if a > maxim {
                maxim = a;
            }
            a = 0;
        } else {
            a += 1;
        }
    }

    if a > maxim {
        maxim = a;
    }
    println!("Caractere {}", maxim);

    let bytes = s.as_bytes();

    maxim = 0;
    a = 0;

    for i in bytes {
        if *i as char == '\n' {
            if a > maxim {
                maxim = a;
            }
            a = 0;
        } else {
            a += *i as usize;
        }
    }

    if a > maxim {
        maxim = a;
    }
    println!("Bytes{}", maxim);
}
