fn checked_add_u32(a: u32, b: u32) -> u32 {
    match a.checked_add(b) {
        Some(rezultat) => rezultat,
        None => panic!("Overflow pentru adunarea a doua numere"),
    }
}

fn checked_multiply_u32(a: u32, b: u32) -> u32 {
    match a.checked_mul(b) {
        Some(rezultat) => rezultat,
        None => panic!("Overflow pentru produsul a doua numere"),
    }
}

fn main() {
    let primul_nr: u32 = 4294967295;
    let aldoilea_nr: u32 = 2;

    let suma = checked_add_u32(primul_nr, aldoilea_nr);
    let produs = checked_multiply_u32(primul_nr, aldoilea_nr);

    println!("Suma: {}", suma);
    println!("Produs: {}", produs);
}
