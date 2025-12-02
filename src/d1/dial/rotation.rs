pub struct Rotation {
    pub direction: char,
    pub steps: i32,
}

impl Rotation {
    pub fn delta(&self) -> i32 {
        let multiplier = if self.direction == 'L' { -1 } else { 1 };

        self.steps * multiplier
    }
}

impl From<&str> for Rotation {
    fn from(line: &str) -> Rotation {
        let mut chars = line.chars();

        let direction = match chars.next() {
            Some('R') => 'R',
            Some('L') => 'L',
            _ => panic!("Failed to parse direction {}", line),
        };

        let steps = match chars.as_str().parse::<i32>() {
            Ok(steps) => steps,
            _ => panic!(
                "Failed to parse line {}: characters 2 and up must be digits",
                chars.as_str()
            ),
        };

        Rotation { direction, steps }
    }
}
