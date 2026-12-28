// Copied from Chapter 5
#[derive(Debug, PartialEq)]
pub struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    pub fn can_hold(&self, other: &Self) -> bool {
        self.width > other.width && self.height > other.height
    }

    pub fn square(size: u32) -> Self {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn larger_can_hold_smaller() {
        let r1 = Rectangle {
            width: 8,
            height: 7,
        };
        let r2 = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(r1.can_hold(&r2));
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let r1 = Rectangle {
            width: 8,
            height: 7,
        };
        let r2 = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(!r2.can_hold(&r1));
    }

    #[test]
    fn square_duplicates_sides() {
        assert_eq!(
            Rectangle::square(5),
            Rectangle {
                width: 5,
                height: 5
            },
        );
    }

}
