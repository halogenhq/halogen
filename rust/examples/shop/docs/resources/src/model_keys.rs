//! The samples of docs/resources/models.md.

//#region resources/models/view
use laravel::model::model;

#[model]
pub struct CountryTotal {
    #[key]
    pub country: String,
    pub customers: i64,
}
//#endregion resources/models/view
