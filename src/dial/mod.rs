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
        let mut remaining_rotation = rotation.steps;

        while remaining_rotation != 0 {
            self.position += rotation.direction;
            remaining_rotation -= 1;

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
            "{}: {} ({})",
            rotation.delta(),
            self.position,
            self.zero_clicks,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        let dial = Dial::new();

        assert!(dial.position == 50);
        assert!(dial.zero_clicks == 0);
    }

    fn assert_single_rotation(delta: i32, position: i32, zero_clicks: i32) {
        let mut dial = Dial::new();
        dial.rotate(Rotation::new(delta));

        assert!(dial.position == position);
        assert!(dial.zero_clicks == zero_clicks);
    }

    #[test]
    fn roll_up() {
        assert_single_rotation(10, 60, 0);
    }

    #[test]
    fn roll_down() {
        assert_single_rotation(-10, 40, 0);
    }

    #[test]
    fn roll_down_to_zero() {
        assert_single_rotation(-50, 0, 1);
    }

    #[test]
    fn roll_up_to_zero() {
        assert_single_rotation(50, 0, 1);
    }

    #[test]
    fn roll_down_through_zero_once() {
        assert_single_rotation(-100, 50, 1);
    }

    #[test]
    fn roll_up_through_zero_once() {
        assert_single_rotation(100, 50, 1);
    }

    #[test]
    fn roll_up_through_zero_multiple_revolutions_land_on_zero() {
        assert_single_rotation(1050, 0, 11);
    }

    #[test]
    fn roll_down_through_zero_multiple_revolutions_land_on_zero() {
        assert_single_rotation(-1050, 0, 11);
    }

    #[test]
    fn roll_down_partial() {
        assert_single_rotation(-60, 90, 1);
    }

    #[test]
    fn roll_up_partial() {
        assert_single_rotation(60, 10, 1);
    }

    #[test]
    fn roll_up_from_zero_partial() {
        let mut dial = Dial::new();
        dial.rotate(Rotation::new(50));
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 1);

        dial.rotate(Rotation::new(30));
        assert!(dial.position == 30);
        assert!(dial.zero_clicks == 1);

        dial.rotate(Rotation::new(-31));
        assert!(dial.position == 99);
        assert!(dial.zero_clicks == 2);
    }

    #[test]
    fn roll_down_from_zero_partial() {
        let mut dial = Dial::new();
        dial.rotate(Rotation::new(50));
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 1);

        dial.rotate(Rotation::new(-30));
        assert!(dial.position == 70);
        assert!(dial.zero_clicks == 1);

        dial.rotate(Rotation::new(31));
        assert!(dial.position == 1);
        assert!(dial.zero_clicks == 2);
    }

    #[test]
    fn chained_roll() {
        let mut dial = Dial::new();
        dial.rotate(Rotation::new(50));
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 1);

        dial.rotate(Rotation::new(-100));
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 2);

        dial.rotate(Rotation::new(0));
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 2);

        dial.rotate(Rotation::new(17));
        assert!(dial.position == 17);
        assert!(dial.zero_clicks == 2);

        dial.rotate(Rotation::new(-18));
        assert!(dial.position == 99);
        assert!(dial.zero_clicks == 3);

        dial.rotate(Rotation::new(-99));
        assert!(dial.position == 0);
        assert!(dial.zero_clicks == 4);
    }
}
