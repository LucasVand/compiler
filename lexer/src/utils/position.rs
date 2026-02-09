
#[derive(Clone, Copy, Debug)]
pub struct Position {
    line: usize,
    col: usize,
}
impl Position {
    pub const ZERO: Position = Position { line: 0, col: 0 };
    pub fn new(line: usize, col: usize) -> Position {
        Position {
            line: line,
            col: col,
        }
    }
    pub fn incriment(&mut self, ch: char) {
        if ch == '\n' {
            self.col = 0;
            self.line += 1;
        } else {
            self.col += 1;
        }
    }
}
