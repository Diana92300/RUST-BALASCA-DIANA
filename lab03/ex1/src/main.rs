fn is_prime(nr: u16) -> bool {
    if nr <= 1 || nr % 2 == 0 || nr % 3 == 0 {
        return false;
    }
    if nr <= 3 {
        return true;
    }

    let mut primul_nr: u32 = 5;
    let mut doi: u32 = 2;
    while primul_nr * primul_nr <= nr as u32 {
        if nr as u32 % primul_nr == 0 {
            return false;
        }
        primul_nr += doi;
        doi = 6 - doi;
    }
    true
}

fn next_prime(nr: u16) -> Option<u16> {
    let mut num = nr + 1;
    while num < 65535 {
        if is_prime(num) {
            return Some(num);
        }
        num += 1;
    }
    None
}

fn main() {
    let x: u16 = 65520;
    match next_prime(x) {
        Some(response) => println!("Urmatorul numar prim {}", response),
        None => println!("Nu gasesc urmatorul numar prim"),
    }
}
