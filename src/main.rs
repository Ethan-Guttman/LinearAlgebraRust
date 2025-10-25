pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<Vec<f64>>,
}




// Matrix is zero indexed so the first row is 0 and the third column would be 2
impl Matrix {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![vec![0.0; cols]; rows],
        }
    }


    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.data[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        self.data[row][col] = value;
    }

    fn determinant(&self) -> f64 {
        if self.rows != self.cols {
            panic!("Matrix is not square");
        }

        if self.rows == 2 {
            return self.determinant2x2(0, 0);
        }

        return 0.0
    }


    fn determinant2x2(&self, top_left_row: usize, top_left_col: usize,) -> f64 {
        let top_left = self.data[top_left_row][top_left_col];
        let top_right = self.data[top_left_row][top_left_col + 1];
        let bottom_left = self.data[top_left_row + 1][top_left_col];
        let bottom_right = self.data[top_left_row + 1][top_left_col + 1];

        return (top_left * bottom_right - top_right * bottom_left) * ((-1.0_f64).powf((top_left_row + top_left_col + 2) as f64));
    }

    pub fn invertible(&self) -> bool {
        return self.determinant() != 0.0;
    }
}


pub fn main() {
    let mut matrix = Matrix::new(2, 2);
    matrix.set(0, 0, 1.0);
    matrix.set(0, 1, 2.0);
    matrix.set(1, 0, 3.0);
    matrix.set(1, 1, 4.0);
    println!("Determinant: {}", matrix.determinant2x2(0, 0));
    println!("Invertible: {}", matrix.invertible());


    let mut matrix2 = Matrix::new(2, 2);
    matrix2.set(0, 0, 3.0);
    matrix2.set(0, 1, 0.0);
    matrix2.set(1, 0, 4.0);
    matrix2.set(1, 1, 0.0);
    println!("Determinant: {}", matrix2.determinant2x2(0, 0));
    println!("Invertible: {}", matrix2.invertible());
}
