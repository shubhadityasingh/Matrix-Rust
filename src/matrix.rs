use rand::Rng;
use std::ops::Add;

pub struct Matrix {
    rows: usize,
    cols: usize,
    pub data: Vec<f64>
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, value: f64) -> Self {
        Self {rows, cols, data: vec![value; rows * cols]}
    }

    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {rows, cols, data: vec![0.0; rows * cols]}
    }

    pub fn random(rows: usize, cols: usize) -> Self {
        let mut rng = rand::rng();
        let randvec: Vec<f64> = (0..rows*cols).map(|_| rng.random_range(-1.0..=1.0)).collect();
        Self{rows, cols, data: randvec}
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    pub fn display_matrix(&self) {
        for i in 0..self.rows {
            for j in 0..self.cols {
                print!("{}\t", self.data[self.cols * i + j]);
            }
            println!();
        }
    }

    pub fn add(&self, m2: &Matrix) -> Matrix {
        assert!(self.rows == m2.rows && self.cols == m2.cols);
        let mut output: Matrix = Matrix::zeros(self.rows, self.cols);
        for i in 0..self.len() {
            output.data[i] = self.data[i] + m2.data[i];
        }
        output
    }

    pub fn subtract(&self, m2: &Matrix) -> Matrix {
        assert!(self.rows == m2.rows && self.cols == m2.cols);
        let mut output: Matrix = Matrix::zeros(self.rows, self.cols);
        for i in 0..self.len() {
            output.data[i] = self.data[i] - m2.data[i];
        }
        output
    }

    pub fn mul(&self, m2: &Matrix) -> Matrix {
        assert!(self.rows == m2.rows && self.cols == m2.cols);
        let mut output: Matrix = Matrix::zeros(self.rows, self.cols);
        for i in 0..self.len() {
            output.data[i] = self.data[i] * m2.data[i];
        }
        output
    }

    pub fn div(&self, m2: &Matrix) -> Matrix {
        assert!(self.rows == m2.rows && self.cols == m2.cols);
        let mut output: Matrix = Matrix::zeros(self.rows, self.cols);
        for i in 0..self.len() {
            output.data[i] = self.data[i] / m2.data[i];
        }
        output
    }
}

// impl Add for Matrix {
//     type Output = Matrix;
//     fn add(self, m2: Matrix) -> Matrix {
//         assert!(self.rows == m2.rows && self.cols == m2.cols);
//         let mut output: Matrix = Matrix::zeros(self.rows, self.cols);
//         for i in 0..self.len() {
//             output.data[i] = self.data[i] + m2.data[i];
//         }
//         output
//     }
// }