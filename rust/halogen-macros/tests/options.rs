//! `#[derive(HasLabel, HasOptions)]` on a unit-only enum.

use halogen::{HasLabel, HasOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, HasLabel, HasOptions)]
#[serde(rename_all = "snake_case")]
enum Status {
    Draft,
    InReview,
    #[label("Live")]
    Published,
}

#[test]
fn variants_are_labelled_by_their_name_or_their_label() {
    assert_eq!(Status::Draft.label(), "Draft");
    assert_eq!(Status::InReview.label(), "In review");
    assert_eq!(Status::Published.label(), "Live");
}

#[test]
fn every_variant_is_an_option_in_its_order() {
    assert_eq!(Status::VALUES, [Status::Draft, Status::InReview, Status::Published]);
    assert_eq!(Status::options()[1], (Status::InReview, "In review".to_owned()));
}
