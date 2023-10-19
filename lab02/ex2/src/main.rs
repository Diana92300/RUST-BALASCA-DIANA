fn add_chars_n(s: &mut String, c: char, i: i32) -> &mut String {
    let mut z = i;
    while z > 0 {
        s.push(c);
        z = z - 1;
    }

    return s;
}
fn main() {
    let mut s = String::from("");
    let mut i = 0;
    while i < 26 {
        let c = (i as u8 + 'a' as u8) as char;
        add_chars_n(&mut s, c, 26 - i);

        i += 1;
    }
    print!("{}", s);
}
