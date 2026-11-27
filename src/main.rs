use std::collections::HashSet;

fn main() {
    let mut sudoku = Sudoku::fixed_grid();
    sudoku.create_gaps(0.1);

    for row in &sudoku.rows {
        println!("{:?}", row.cells);
    }
    println!("\n");

    sudoku.solve();

    for row in &sudoku.rows {
        println!("{:?}", row.cells);
    }
}

struct Sudoku {
    rows: [Row; 9],
}

struct Row {
    cells: [u8; 9],
}

fn solve_array(a: &mut [u8; 9]) -> Option<(Vec<usize>, HashSet<u8>)> {
    let mut gaps: Vec<usize> = Vec::new();
    let mut remainders = HashSet::from([1, 2, 3, 4, 5, 6, 7, 8, 9]);
    for i in 0..9 {
        if a[i] == 0 {
            gaps.push(i)
        } else {
            remainders.remove(&a[i]);
        }
    }
    if remainders.len() == 1 {
        for v in remainders.drain() {
            let gap = gaps.get(0);
            match gap {
                Some(gap) => a[*gap] = v,
                None => panic!("One remainder left but no gaps???"),
            }
        }
    } 
    if remainders.len() <= 1 {
        return None
    }
    Some((gaps, remainders))
}

impl Sudoku {
    fn fixed_grid() -> Self {
        Self {
            rows: [
                Row { cells: [5, 3, 4, 6, 7, 8, 9, 1, 2] },
                Row { cells: [6, 7, 2, 1, 9, 5, 3, 4, 8] },
                Row { cells: [1, 9, 8, 3, 4, 2, 5, 6, 7] },
                Row { cells: [8, 5, 9, 7, 6, 1, 4, 2, 3] },
                Row { cells: [4, 2, 6, 8, 5, 3, 7, 9, 1] },
                Row { cells: [7, 1, 3, 9, 2, 4, 8, 5, 6] },
                Row { cells: [9, 6, 1, 5, 3, 7, 2, 8, 4] },
                Row { cells: [2, 8, 7, 4, 1, 9, 6, 3, 5] },
                Row { cells: [3, 4, 5, 2, 8, 6, 1, 7, 9] },
            ],
        }
    }

    fn create_gaps(&mut self, gap_rate: f32) {
        if gap_rate > 1.0 || gap_rate < 0.0 {
            panic!("Gap Rate needs to be between 0 and 1.")
        }

        for row in self.rows.iter_mut() {
            for cell in row.cells.iter_mut() {
                if rand::random_range(0.0..=1.0) < gap_rate {
                    *cell = 0
                }
            }
        }
    }

    fn column(&self, idx: usize) -> [u8; 9] {
        let mut column: [u8; 9] = [0; 9];
        for i in 0..9 {
            column[i] = self.rows[i].cells[idx]
        }
        column
    }

    fn set_column(&mut self, idx: usize, a: [u8; 9]) {
        for i in 0..9 {
            self.rows[i].cells[idx] = a[i]
        }
    }

    fn block(&self, row: usize, column: usize) -> [u8; 9] {
        let mut block: [u8; 9] = [0; 9];
        for i in 0..3 {
            for j in 0..3 {
                block[i * 3 + j] = self.rows[row * 3 + i].cells[column * 3 + j]
            }
        }
        block
    }

    fn set_block(&mut self,row: usize, column: usize, a: [u8; 9]) {
        for i in 0..3 {
            for j in 0..3 {
                self.rows[row * 3 + i].cells[column * 3 + j] = a[i * 3 + j]
            }
        }
    }

    fn solve(&mut self) {
        for i in 0..9 {
            solve_array(&mut self.rows[i].cells);

            let mut column = self.column(i);
            solve_array(&mut column);
            self.set_column(i, column);
        }
        for i in 0..3 {
            for j in 0..3 {
                let mut block = self.block(i, j);
                solve_array(&mut block);
                self.set_block(i, j, block);
            }
        }
    }
}
