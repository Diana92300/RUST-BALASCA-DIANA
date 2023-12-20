use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::io::{self, Write};

struct Cache {
    data: RefCell<HashMap<i32, bool>>,
    order: RefCell<VecDeque<i32>>,
    capacity: usize,
}

impl Cache {
    fn new(capacity: usize) -> Self {
        Self {
            data: RefCell::new(HashMap::new()),
            order: RefCell::new(VecDeque::new()),
            capacity,
        }
    }

    fn check_prime(&self, number: i32) -> Option<bool> {
        self.data.borrow().get(&number).copied()
    }

    fn insert(&self, number: i32, is_prime: bool) {
        let mut data = self.data.borrow_mut();
        let mut order = self.order.borrow_mut();

        if data.len() == self.capacity {
            if let Some(oldest) = order.pop_front() {
                data.remove(&oldest);
            }
        }

        data.insert(number, is_prime);
        order.push_back(number);
    }
}

fn is_prime(number: i32) -> bool {
    if number <= 1 {
        return false;
    }
    for i in 2..=(number as f64).sqrt() as i32 {
        if number % i == 0 {
            return false;
        }
    }
    true
}

fn main() {
    let cache = Cache::new(10);

    loop {
        print!("Enter a number (or 'end' to exit): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        if input.trim() == "end" {
            break;
        }

        let number = match input.trim().parse::<i32>() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input. Please enter a valid number.");
                continue;
            }
        };

        match cache.check_prime(number) {
            Some(is_prime) => println!(
                "{} is {} (cached)",
                number,
                if is_prime { "prime" } else { "not prime" }
            ),
            None => {
                let prime_status = is_prime(number);
                println!(
                    "{} is {} (calculated)",
                    number,
                    if prime_status { "prime" } else { "not prime" }
                );
                cache.insert(number, prime_status);
            }
        }
    }
}
