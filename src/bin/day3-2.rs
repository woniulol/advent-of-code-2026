#[derive(Debug)]
struct DotMap {
    map: Vec<Vec<u8>>,
    rows: usize,
    cols: usize,
}

impl DotMap {
    fn init(fp: &str) -> Self {
        let mut dotmap: Vec<Vec<u8>> = vec![];
        for line in std::fs::read_to_string(fp).unwrap().lines() {
            dotmap.push(line.bytes().collect());
        }
        return Self {
            rows: dotmap.len(),
            cols: dotmap.get(0).unwrap().len(),
            map: dotmap,
        };
    }

    fn get_point(&self, p: &Dot) -> Option<u8> {
        if p.x > self.rows || p.y >= self.rows {
            return None;
        } else {
            return Some(*self.map.get(p.x).unwrap().get(p.y).unwrap());
        }
    }

    fn is_tree(&self, p: &Dot) -> bool {
        if let Some(symbol) = self.get_point(p) {
            return symbol == b'#';
        } else {
            return false;
        }
    }
}

#[derive(Debug)]
struct Offset {
    x: i32,
    y: i32,
}

impl Offset {
    fn new(x: i32, y: i32) -> Self {
        return Self { x, y };
    }
}

#[derive(Debug)]
struct Dot {
    x: usize,
    y: usize,
}

impl Dot {
    fn new(x: usize, y: usize) -> Self {
        return Self { x, y };
    }

    fn get_offset(&self, next: &Dot) -> Offset {
        Offset::new(next.x as i32 - self.x as i32, next.y as i32 - self.y as i32)
    }

    fn take_offset(&self, offset: Offset) -> Result<Dot, std::num::TryFromIntError> {
        return Ok(Dot::new(
            usize::try_from(self.x as i32 + offset.x)?,
            usize::try_from(self.y as i32 + offset.y)?,
        ));
    }
}

fn main() {
    let mut count = 0;
    let dotmap: DotMap = DotMap::init("data/day3.txt");

    for i in 0..dotmap.rows {
        for j in 0..dotmap.cols {
            let top_left = Dot::new(i, j);
            if !dotmap.is_tree(&top_left) {
                continue;
            }

            for k in i..dotmap.rows {
                for l in j + 1..dotmap.cols {
                    let top_right = Dot::new(k, l);
                    if !dotmap.is_tree(&top_right) {
                        continue;
                    }

                    // x, y in offset will always be positive
                    let offset = top_left.get_offset(&top_right);
                    let Ok(bottom_left) = top_left.take_offset(Offset::new(-offset.y, offset.x))
                    else {
                        continue;
                    };

                    if !dotmap.is_tree(&bottom_left) {
                        continue;
                    }

                    let Ok(bottom_righ) = bottom_left.take_offset(offset) else {
                        continue;
                    };

                    if !dotmap.is_tree(&bottom_righ) {
                        continue;
                    }

                    println!("bottom_left: {bottom_left:?}");
                    println!("bottom_righ: {bottom_righ:?}");
                    println!("top_left: {top_left:?}");
                    println!("top_right: {top_right:?}");

                    count += 1;
                }
            }
        }
    }

    println!("count: {count}");
}
