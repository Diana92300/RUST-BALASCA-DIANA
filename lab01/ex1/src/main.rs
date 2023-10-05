fn prim(n: u32) -> u32 {
    let mut ok = 1;
    let mut x = 2;
    if n == 0 || n == 1 {
        return 0;
    }
    while x < n {
        if n % x == 0 {
            ok = 0;
        }
        x = x + 1;
    }
    return ok;
}
fn main() {
    let mut n = 0;
    while n <= 100 {
        if prim(n) == 1 {
            println!("{}", n);
        }
        n = n + 1;
    }
}
