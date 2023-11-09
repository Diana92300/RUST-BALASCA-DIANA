fn paint(canvas: &mut [[char; 50]; 10], x: usize, y: usize, color_ascii: u8) {
    let color = color_ascii as char;
    canvas[x][y] = color;
}
fn main() {
    let mut canvas = [[' '; 50]; 10];
    paint(&mut canvas, 5, 5, 42);
    paint(&mut canvas, 5, 6, 41);
    paint(&mut canvas, 5, 7, 43);
    paint(&mut canvas, 5, 8, 44);
    paint(&mut canvas, 5, 9, 65);
    paint(&mut canvas, 1, 30, 81);
    paint(&mut canvas, 1, 31, 82);
    paint(&mut canvas, 1, 32, 83);
    paint(&mut canvas, 1, 33, 84);
    paint(&mut canvas, 1, 34, 85);
    paint(&mut canvas, 1, 35, 86);
    for i in 0..10 {
        for j in 0..50 {
            print!("{}", canvas[i][j]);
        }
        println!("");
    }
}
