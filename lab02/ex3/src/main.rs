fn add_space(mut s: String, n: u32) -> String {
    let mut i = 0;
    while i < n {
        s.push_str(" ");
        i += 1;
    }
    s
}

fn add_integer(mut s: String, i: u32) -> String {
    let mut st = String::new();
    let mut y = i;
    let mut rev = 0;
    let mut n = 0;

    while y > 0 {
        rev = rev * 10 + y % 10;
        y /= 10;
    }

    while rev > 0 {
        if n % 3 == 0 && n != 0 {
            st.push('_');
        }
        let c = (rev % 10) as u8 + '0' as u8;
        st.push(c as char);
        rev /= 10;
        n += 1;
    }

    s.push_str(&st);
    s
}

fn add_float(mut s: String, fl: f64) -> String {
    let eps: f64 = 0.1;
    s = add_integer(s, fl.floor() as u32);
    s.push('.');

    let mut f: f64 = fl.abs().fract();

    while (f.round() - f).abs() <= eps {
        f = 10.0 * f;
        if f.trunc() == 0.0 {
            s.push('0');
        }
    }

    while (f.round() - f).abs() > eps {
        f = 10.0 * f;
        if f.trunc() == 0.0 {
            s.push('0');
        }
    }

    s = add_integer(s, f.round() as u32);
    s
}

fn add_str(mut s: String, slice: &str) -> String {
    s.push_str(slice);
    s
}
fn main() {
    let mut s = String::new();
    let text: String = String::from(
        "I   RUST. Most crate and lastest is downloaded has downloads the version 2.038.",
    );

    s = add_space(s, 40);
    s = add_str(s, &text[0..1]);
    s = add_space(s, 1);
    s += "\u{1F49A}";
    s = add_space(s, 40);
    s += "\n";
    s = add_space(s, 40);
    s = add_str(s, &text[4..9]);
    s = add_space(s, 40);
    s += "\n";
    s += "\n";
    s = add_space(s, 4);
    s = add_str(s, &text[10..14]);
    s = add_space(s, 11);
    s = add_str(s, &text[15..20]);
    s = add_space(s, 6);
    s = add_integer(s, 306437968);
    s = add_space(s, 11);
    s = add_str(s, &text[21..24]);
    s = add_space(s, 5);
    s = add_str(s, &text[25..32]);
    s = add_space(s, 9);
    s = add_str(s, &text[33..35]);
    s = add_space(s, 7);
    s += "\n";
    s = add_space(s, 9);
    s = add_str(s, &text[36..46]);
    s = add_space(s, 8);
    s = add_str(s, &text[47..50]);
    s = add_space(s, 13);
    s = add_str(s, &text[51..61]);
    s = add_space(s, 4);
    s = add_str(s, &text[62..65]);
    s = add_space(s, 8);
    s = add_str(s, &text[65..73]);
    s = add_space(s, 3);
    s = add_float(s, 2.038);
    s += ".";
    println!("{}", s);
}
