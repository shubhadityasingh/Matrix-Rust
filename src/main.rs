mod matrix;
use matrix::Matrix;

fn main() {
    let m1: Matrix = Matrix::new(2, 3, 7.0);
    let m2: Matrix = Matrix::zeros(4, 2);
    let m3: Matrix = Matrix::random(4, 4);
    m1.display_matrix();
    m2.display_matrix();
    m3.display_matrix();
    println!("{:?}", m3.shape());
    println!("{}", m3.len());


    let m4: Matrix = Matrix::new(3, 4, 4.0);
    let m5: Matrix = Matrix::new(3, 4, 5.0);
    m4.mul(&m5).display_matrix();
    m5.display_matrix();
    m4.add(&m5).display_matrix();
    m5.display_matrix();
}