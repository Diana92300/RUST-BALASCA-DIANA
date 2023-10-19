fn add_chars_n(s: String, c: char, i: i32) -> String {
    let mut z = i;
    let mut t = s;
    while z > 0 {
        t.push(c);
        z = z - 1;
    }
    return t;
}
fn main() {
    let mut s = String::from("");
    let mut i = 0;
    while i < 26 {
        let c = (i as u8 + 'a' as u8) as char;
        s = add_chars_n(s, c, 26 - i);

        i += 1;
    }

    print!("{}", s);
}
