pub struct Rotation {
    pub direction: i32,
    pub steps: i32,
}

impl Rotation {
    pub fn delta(&self) -> i32 {
        self.direction * self.steps
    }

    pub fn new(delta: i32) -> Rotation {
        Rotation {
            direction: if delta > 0 { 1 } else { -1 },
            steps: delta.abs(),
        }
    }
}

impl From<&str> for Rotation {
    fn from(line: &str) -> Rotation {
        let mut chars = line.chars();

        let direction = match chars.next() {
            Some('R') => 1,
            Some('L') => -1,
            _ => panic!("Failed to parse direction {}", line),
        };

        let steps = match chars.as_str().parse::<i32>() {
            Ok(steps) => steps,
            _ => panic!(
                "Failed to parse line {}: characters 2 and up must be digits",
                chars.as_str()
            ),
        };

        Rotation::new(steps * direction)
    }
}
