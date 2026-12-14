use halogen::HookComponent;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceNoteProps {
    pub text: String,
}

/// The hook component that shows the note beside a product's price.
pub struct PriceNote;

impl HookComponent for PriceNote {
    const COMPONENT: &'static str = "PriceNote";
    type Props = PriceNoteProps;
}
