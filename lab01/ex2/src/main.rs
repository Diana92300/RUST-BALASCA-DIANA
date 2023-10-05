fn coprim(x: u32, y: u32) -> u32 {
    let mut a = x;
    let mut b = y;
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 1 {
        1
    } else {
        0
    }
}
fn main() {
    let mut a = 0;
    while a <= 100 {
        let mut b = a + 1;
        while b <= 100 {
            if coprim(a, b) == 1 {
                println!("a={}, b={} ", a, b);
            }
            b = b + 1;
        }
        a = a + 1;
    }
}
