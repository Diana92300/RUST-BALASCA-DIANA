#[derive(PartialEq, Debug)]
enum Eroare {
    OverflowAdunare,
    OverflowProdus,
}

fn checked_add_u32(a: u32, b: u32) -> Result<u32, Eroare> {
    match a.checked_add(b) {
        Some(rezultat) => Ok(rezultat),
        None => Err(Eroare::OverflowAdunare),
    }
}

fn checked_multiply_u32(a: u32, b: u32) -> Result<u32, Eroare> {
    match a.checked_mul(b) {
        Some(rezultat) => Ok(rezultat),
        None => Err(Eroare::OverflowProdus),
    }
}

fn use_checked_operations(a: u32, b: u32) -> Result<u32, Eroare> {
    let suma = match checked_add_u32(a, b) {
        Ok(rezultat) => rezultat,
        Err(err) => return Err(err),
    };

    let produs = match checked_multiply_u32(suma, suma) {
        Ok(rezultat) => rezultat,
        Err(err) => return Err(err),
    };

    Ok(produs)
}

fn main() {
    let primul_numar: u32 = 4294967295;
    let aldoilea_numar: u32 = 1;

    match use_checked_operations(primul_numar, aldoilea_numar) {
        Ok(rezultat) => println!("Rezultat: {}", rezultat),
        Err(err) => {
            eprintln!("Eroare: {:?}", err);
        }
    }
}
