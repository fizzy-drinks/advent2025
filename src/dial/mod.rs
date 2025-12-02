mod rotation;
use rotation::Rotation;

pub struct Dial {
    position: i32,
    zero_clicks: i32,
}

impl Dial {
    pub fn new() -> Dial {
        Dial {
            position: 50,
            zero_clicks: 0,
        }
    }

    pub fn rotate(&mut self, rotation: Rotation) {
        let mut remaining_rotation = rotation.delta();

        while remaining_rotation != 0 {
            let step = if rotation.direction == 'R' { 1 } else { -1 };

            self.position += step;
            remaining_rotation -= step;

            if self.position >= 100 {
                self.position -= 100;
            }

            if self.position < 0 {
                self.position += 100;
            }

            if self.position == 0 {
                self.zero_clicks += 1;
            }
        }

        println!(
            "{}{},{},{}",
            rotation.direction, rotation.steps, self.position, self.zero_clicks,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn new() {
        let dial = Dial::new();

        assert!(dial.position == 50);
        assert!(dial.zero_clicks == 0);
    }

    fn assert_single_rotation(instruction: &str, position: i32, zero_clicks: i32) {
        let mut dial = Dial::new();
        dial.rotate(instruction.into());

        assert!(dial.position == position);
        assert!(dial.zero_clicks == zero_clicks);
    }

    #[test]
    fn roll_up() {
        assert_single_rotation("R10", 60, 0);
    }

    #[test]
    fn roll_down() {
        assert_single_rotation("L10", 40, 0);
    }

    #[test]
    fn roll_down_to_zero() {
        assert_single_rotation("L50", 0, 1);
    }

    #[test]
    fn roll_up_to_zero() {
        assert_single_rotation("R50", 0, 1);
    }

    #[test]
    fn roll_down_through_zero_once() {
        assert_single_rotation("L100", 50, 1);
    }

    #[test]
    fn roll_up_through_zero_once() {
        assert_single_rotation("R100", 50, 1);
    }

    #[test]
    fn roll_up_through_zero_multiple_revolutions_land_on_zero() {
        assert_single_rotation("R1050", 0, 11);
    }

    #[test]
    fn roll_down_through_zero_multiple_revolutions_land_on_zero() {
        assert_single_rotation("L1050", 0, 11);
    }

    #[test]
    fn roll_down_partial() {
        assert_single_rotation("L60", 90, 1);
    }

    #[test]
    fn roll_up_partial() {
        assert_single_rotation("R60", 10, 1);
    }

    #[test]
    fn roll_up_from_zero_partial() {
        let mut dial = Dial::new();
        dial.rotate("R50".into());
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 1);

        dial.rotate("R30".into());
        assert!(dial.position == 30);
        assert!(dial.zero_clicks == 1);

        dial.rotate("L31".into());
        assert!(dial.position == 99);
        assert!(dial.zero_clicks == 2);
    }

    #[test]
    fn roll_down_from_zero_partial() {
        let mut dial = Dial::new();
        dial.rotate("R50".into());
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 1);

        dial.rotate("L30".into());
        assert!(dial.position == 70);
        assert!(dial.zero_clicks == 1);

        dial.rotate("R31".into());
        assert!(dial.position == 1);
        assert!(dial.zero_clicks == 2);
    }

    #[test]
    fn chained_roll() {
        let mut dial = Dial::new();

        dial.rotate("R50".into());
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 1);

        dial.rotate("L100".into());
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 2);

        dial.rotate("R0".into());
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 2);

        dial.rotate("R17".into());
        assert!(dial.position == 17);
        assert!(dial.zero_clicks == 2);

        dial.rotate("L18".into());
        assert!(dial.position == 99);
        assert!(dial.zero_clicks == 3);

        dial.rotate("L99".into());
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 4);
    }

    use itertools::Itertools;

    #[test]
    fn validate_full_input() {
        let input = read_to_string("test/input.csv").unwrap();
        let input = input.lines().map(|l| l.split(','));

        let test = read_to_string("test/test.csv").unwrap();
        let test = test.lines().map(|l| l.split(','));

        let mut dial = Dial::new();

        let test_seq = test.zip(input);
        test_seq.for_each(|(test, actual)| {
            let (expected_input, expected_position, expected_zeroes) =
                test.take(3).collect_tuple().unwrap();

            let actual_input = actual.take(1).next().unwrap();

            assert!(expected_input == actual_input);

            dial.rotate(actual_input.into());

            assert!(
                dial.position == expected_position.parse().unwrap(),
                "{} != {}",
                dial.position,
                expected_position
            );

            assert!(
                dial.zero_clicks == expected_zeroes.parse().unwrap(),
                "{} != {}",
                dial.zero_clicks,
                expected_zeroes
            );
        });
    }
}
