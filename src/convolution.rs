#[derive(Debug)]
pub struct Matrix<T>
{
  data: Vec<T>,
  rows: usize,
  cols: usize,
}

impl<T: Clone + Default> Matrix<T> {
  // Create a new matrix with given dimensions
  pub fn new(rows: usize, cols: usize) -> Self
  {
    Self {
      data: vec![T::default(); rows * cols],
      rows,
      cols,
    }
  }

  // Set a value at specific row and column
  pub fn set(&mut self, r: usize, c: usize, value: T)
  {
    if r < self.rows && c < self.cols
    {
      self.data[r * self.cols + c] = value;
    }
  }

  // Get a value
  pub fn get(&self, r: usize, c: usize) -> Option<&T>
  {
    if r < self.rows && c < self.cols
    {
      Some(&self.data[r * self.cols + c])
    }
    else
    {
      None
    }
  }

  pub fn convolution<F>(&mut self, function: F)
    where F: Fn(&SubMatrix<T>) -> T
  {
    for row_index in 0..self.rows
    {
      for col_index in 0..self.cols
      {
        let sub_matrix = SubMatrix::<T>::new(&self, row_index, col_index);
        self.set(row_index, col_index, function(&sub_matrix))
      }
    }
  }
}

#[derive(Debug)]
pub struct SubMatrix<'m, T>
{
  matrix: &'m Matrix<T>,
  center_row: usize,
  center_col: usize,
}

// 1. Immutable Indexing: SubMatrix[(r, c)]
impl<'m, T: Clone + Default> SubMatrix<'m, T>
{
  pub fn new(matrix: &'m Matrix<T>, center_row: usize, center_col: usize) -> Self
  {
    Self {
      matrix: matrix,
      center_row: center_row,
      center_col: center_col
    }
  }

  pub fn get(&self, row_offset: isize, col_offset: isize) -> Option<&T>
  {
    let row_index = self.center_row.checked_add_signed(row_offset)?;
    let col_index = self.center_col.checked_add_signed(col_offset)?;
    if row_index < self.matrix.rows && col_index < self.matrix.cols
    {
      self.matrix.get(row_index, col_index)
    }
    else
    {
      None
    }
  }
}

#[cfg(test)]
mod test
{
  // Import everything from the outer module (our add function)
  use super::*;

  // Annotate the function as a test case
  #[test]
  fn test_matrix_int()
  {
    let mut my_matrix = Matrix::<i32>::new(3, 3);
    // 1, 2, 3
    // 4, 5, 6
    // 7, 8, 9
    my_matrix.set(0, 0, 1);
    my_matrix.set(0, 1, 2);
    my_matrix.set(0, 2, 3);
    my_matrix.set(1, 0, 4);
    my_matrix.set(1, 1, 5);
    my_matrix.set(1, 2, 6);
    my_matrix.set(2, 0, 7);
    my_matrix.set(2, 1, 8);
    my_matrix.set(2, 2, 9);

    println!("{:#?}", my_matrix);
    assert_eq!(Some(&1), my_matrix.get(0, 0));
    assert_eq!(Some(&2), my_matrix.get(0, 1));
    assert_eq!(Some(&3), my_matrix.get(0, 2));
    assert_eq!(Some(&4), my_matrix.get(1, 0));
    assert_eq!(Some(&5), my_matrix.get(1, 1));
    assert_eq!(Some(&6), my_matrix.get(1, 2));
    assert_eq!(Some(&7), my_matrix.get(2, 0));
    assert_eq!(Some(&8), my_matrix.get(2, 1));
    assert_eq!(Some(&9), my_matrix.get(2, 2));

    my_matrix.convolution(|s|
    {
      match (s.get(-1, -1), s.get(1, 1))
      {
        // Both are present
        (Some(&x), Some(&y)) => {
          x + y
        }
        // Only the first is present
        (Some(&x), None) => {
          x
        }
        // Only the second is present
        (None, Some(&y)) => {
          y
        }
        // Neither is present
        (None, None) => {
          0
        }
      }
    });
    println!("{:#?}", my_matrix);
    assert_eq!(Some(&5), my_matrix.get(0, 0));
    assert_eq!(Some(&6), my_matrix.get(0, 1));
    assert_eq!(Some(&0), my_matrix.get(0, 2));
    assert_eq!(Some(&8), my_matrix.get(1, 0));
    assert_eq!(Some(&14), my_matrix.get(1, 1));
    assert_eq!(Some(&6), my_matrix.get(1, 2));
    assert_eq!(Some(&0), my_matrix.get(2, 0));
    assert_eq!(Some(&8), my_matrix.get(2, 1));
    assert_eq!(Some(&14), my_matrix.get(2, 2));
    assert_eq!(None, my_matrix.get(3, 0));
    assert_eq!(None, my_matrix.get(0, 3));
  }

  #[derive(Clone, Debug, Default, PartialEq, Eq)]
  struct TestStruct
  {
    v: i32
  }

  #[test]
  fn test_matrix_struct()
  {
    let mut my_matrix = Matrix::<TestStruct>::new(3, 3);
    // 1, 2, 3
    // 4, 5, 6
    // 7, 8, 9
    my_matrix.set(0, 0, TestStruct { v: 1 });
    my_matrix.set(0, 1, TestStruct { v: 2 });
    my_matrix.set(0, 2, TestStruct { v: 3 });
    my_matrix.set(1, 0, TestStruct { v: 4 });
    my_matrix.set(1, 1, TestStruct { v: 5 });
    my_matrix.set(1, 2, TestStruct { v: 6 });
    my_matrix.set(2, 0, TestStruct { v: 7 });
    my_matrix.set(2, 1, TestStruct { v: 8 });
    my_matrix.set(2, 2, TestStruct { v: 9 });

    println!("{:#?}", my_matrix);
    assert_eq!(Some(&TestStruct { v: 1 }), my_matrix.get(0, 0));
    assert_eq!(Some(&TestStruct { v: 2 }), my_matrix.get(0, 1));
    assert_eq!(Some(&TestStruct { v: 3 }), my_matrix.get(0, 2));
    assert_eq!(Some(&TestStruct { v: 4 }), my_matrix.get(1, 0));
    assert_eq!(Some(&TestStruct { v: 5 }), my_matrix.get(1, 1));
    assert_eq!(Some(&TestStruct { v: 6 }), my_matrix.get(1, 2));
    assert_eq!(Some(&TestStruct { v: 7 }), my_matrix.get(2, 0));
    assert_eq!(Some(&TestStruct { v: 8 }), my_matrix.get(2, 1));
    assert_eq!(Some(&TestStruct { v: 9 }), my_matrix.get(2, 2));

    my_matrix.convolution(|s|
    {
      match (s.get(-1, -1), s.get(1, 1))
      {
        // Both are present
        (Some(x), Some(y)) => {
          TestStruct { v: x.v + y.v }
        }
        // Only the first is present
        (Some(x), None) => {
          TestStruct { v: x.v }
        }
        // Only the second is present
        (None, Some(y)) => {
          TestStruct { v: y.v }
        }
        // Neither is present
        (None, None) => {
          TestStruct { v: 0 }
        }
      }
    });
    println!("{:#?}", my_matrix);
    assert_eq!(Some(&TestStruct { v: 5 }), my_matrix.get(0, 0));
    assert_eq!(Some(&TestStruct { v: 6 }), my_matrix.get(0, 1));
    assert_eq!(Some(&TestStruct { v: 0 }), my_matrix.get(0, 2));
    assert_eq!(Some(&TestStruct { v: 8 }), my_matrix.get(1, 0));
    assert_eq!(Some(&TestStruct { v: 14 }), my_matrix.get(1, 1));
    assert_eq!(Some(&TestStruct { v: 6 }), my_matrix.get(1, 2));
    assert_eq!(Some(&TestStruct { v: 0 }), my_matrix.get(2, 0));
    assert_eq!(Some(&TestStruct { v: 8 }), my_matrix.get(2, 1));
    assert_eq!(Some(&TestStruct { v: 14 }), my_matrix.get(2, 2));
    assert_eq!(None, my_matrix.get(3, 0));
    assert_eq!(None, my_matrix.get(0, 3));
  }

}
