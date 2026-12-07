mod support;

use halogen::table::{NumberConstraint, QueryBuilder, Table};

support::model!(Subscriber { id: i64, email: String });

fn main() {
    let _ = Table::<Subscriber>::new().filters((
        QueryBuilder::new().constraints((NumberConstraint::new(Subscriber::email),)),
    ));
}
