// Each variant is one option, so none holds data.
#[derive(Clone, halogen::HasLabel, halogen::HasOptions)]
enum Plan {
    Free,
    Paid { seats: u32 },
}

fn main() {}
