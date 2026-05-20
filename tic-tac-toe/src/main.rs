fn print_matrix(mat: [[u8; 3]; 3]) {
    println!();
    for row in mat {
        for e in row {
            print!("{}\t", e);
        }
        println!();
    }
    println!();
}

fn main() {
    println!("Tic Tac Toe Game!");
    let mat: [[u8; 3]; 3] = [[0; 3]; 3];
    print_matrix(mat);
}
