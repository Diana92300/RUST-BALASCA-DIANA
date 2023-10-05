fn song(x: u32) {
    if x >= 2 {
        println!("{} bottles of beer on the wall,", x);
        println!("{} bottles of beer.", x);
        println!("Take one down, pass it around,");
        if x >= 3 {
            println!("{} bottles of beer on the wall.", x - 1);
        } else {
            if x == 2 {
                println!("{} bottle of beer on the wall.", x - 1); //sa fie la singular "bottle"
            }
        }
        println!("");
        song(x - 1);
    } else {
        if x == 0 {
            println!("No bottles of beer on the wall,");
            println!("No bottles of beer");
            println!("Go to the store, buy some more");
            println!("99 bottles of beer on the wall.");
        } else {
            if x == 1 {
                println!("{} bottle of beer on the wall,", x);
                println!("{} bottle of beer.", x);
                println!("Take one down, pass it around,");
                println!("No bottles of beer on the wall.");
                println!("");
                song(x - 1);
            }
        }
    }
}
fn main() {
    song(99);
}
