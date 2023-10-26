use thiserror::Error;

#[derive(Error, Debug)]
enum MyError {
    #[error("Sum a char with a number")]
    SumCharWithNumber,
}

fn sum_char_with_number(a: char, b: u32) -> Result<u32, MyError> {
    if a.is_digit(10) {
        return Err(MyError::SumCharWithNumber);
    }
    Ok(a as u32 + b)
}

fn main() {
    let a = '1';
    let b = 2;
    match sum_char_with_number(a, b) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
