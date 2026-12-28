//#region resources/enums/1
use halogen::{HasColor, HasIcon, HasLabel, HasOptions};
use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Copy,
    Serialize,
    Deserialize,
    laravel::Enum,
    HasLabel,
    HasColor,
    HasIcon,
    HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    #[color(Warning)]
    #[icon(Clock)]
    Pending,
    #[color(Info)]
    #[icon(Package)]
    Processing,
    #[color(Primary)]
    #[icon(Truck)]
    Shipped,
    #[color(Success)]
    #[icon(PackageCheck)]
    Delivered,
    #[color(Danger)]
    #[icon(CircleX)]
    Cancelled,
}
//#endregion resources/enums/1

#[cfg(test)]
mod tests {
    use super::OrderStatus;

    #[test]
    fn the_sample_looks_as_the_shop_does() {
        use halogen::{HasColor, HasIcon, HasLabel, HasOptions};

        let sample = OrderStatus::VALUES
            .iter()
            .map(|status| (status.label().text(), status.color(), status.icon()));
        let shop = crate::models::OrderStatus::VALUES
            .iter()
            .map(|status| (status.label().text(), status.color(), status.icon()));
        assert!(sample.eq(shop));
    }
}
