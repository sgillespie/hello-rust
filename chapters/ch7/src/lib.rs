#[allow(unused)]
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
        fn seat_at_table() {}
    }

    mod serving {
        fn take_order() {}
        fn serve_order() {}
        fn take_payment() {}
    }
}

fn deliver_order() {}

#[allow(unused)]
mod back_of_house {
    pub struct Breakfast {
        // Public field
        pub toast: String,
        // Private field
        seasonal_fruit: String,
    }

    pub enum Appetizer {
        Soup,
        Salad,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    fn fix_incorrect_order() {
        // Relative paths
        cook_order();
        // Relative starting with parent (super)
        super::deliver_order();
    }

    fn cook_order() {}
}

use crate::front_of_house::hosting;
// Note: the latter is the idiomatic way to do this
use crate::front_of_house::hosting::add_to_waitlist;

#[allow(unused)]
mod customer {
    pub fn eat_at_restaurant() {
        // Can't do this: `use crate::<...>::hosting` is in a different scope
        // hosting::add_to_waitlist();
        crate::front_of_house::hosting::add_to_waitlist();
    }
}

pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();
    // Relative path
    front_of_house::hosting::add_to_waitlist();
    // Relative in-scope path
    hosting::add_to_waitlist();
    add_to_waitlist();

    let _order1 = back_of_house::Appetizer::Soup;
    let _order2 = back_of_house::Appetizer::Salad;
}

pub fn eat_at_restaurant_breakfast() {
    // Order breakfast in the summer with Rye toast
    let mut meal = back_of_house::Breakfast::summer("Rye");
    // Change our mind about the toast
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast, please", meal.toast);

    // Can't do this: seasonal_fruit is a private field!
    // meal.seasonal_fruit = String::from("blueberries");
}
