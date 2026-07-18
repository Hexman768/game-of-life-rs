const ROWS: usize = 20;
const COLS: usize = 20;

// Create mutable screen buffer
static mut MATRIX: [[i32; ROWS]; COLS] = [[0; ROWS]; COLS];

//
// Create struct for cells - we can hold off on this for now
//
// Create function to draw to screen - done
//
// Create function to clear screen
//
// Create function to check neighbors for specific cell
//
// Loop through all cells and call check_neighbor for each one

fn print_matrix() {
    for y in 0..ROWS {
        for x in 0..COLS {
            unsafe {
                if (MATRIX[y][x] == 0) {
                    print!(" ");
                } else {
                    print!("#");
                }
                //print!("{}", matrix[y][x]);
            }
        }
        println!("");
    }
}

fn print(message: &str) {
    println!("{}", message);
}

fn main() {
    print_matrix();
}
