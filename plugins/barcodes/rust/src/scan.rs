use std::any::{TypeId, type_name};
use std::sync::Arc;

use halogen::custom::{BoxFuture, PageHandler};
use halogen::{AnyPanel, ErasedRecord, HookComponent, ModelResource, PanelUser, RecordLink, ResourceIdentity};
use laravel::db::col;
use laravel::lang;
use laravel::model::Model;
use serde::Serialize;

use crate::SCAN;
use crate::barcode::text_in;
use crate::camera::CameraLabels;
use crate::format::is_digits;
use crate::labels::LabelsPage;

/// How many records of one column a scan answers at most.
const MOST_FOUND: u64 = 20;
/// The most that a QR code holds.
const LONGEST_CODE: usize = 2331;

type Find = Arc<dyn Fn(Vec<String>) -> BoxFuture<'static, Vec<RecordLink>> + Send + Sync>;

/// A column that holds the codes of a model's records.
#[derive(Clone)]
pub(crate) struct Lookup {
    model: TypeId,
    pub(crate) name: &'static str,
    find: Find,
}

impl Lookup {
    pub(crate) fn new<R>(column: &'static str) -> Self
    where
        R: ModelResource<Model: Model, User: PanelUser>,
    {
        Self {
            model: TypeId::of::<R::Model>(),
            name: type_name::<R>(),
            find: Arc::new(move |codes| Box::pin(find::<R>(column, codes))),
        }
    }

    pub(crate) fn resource_in<'p, U: PanelUser>(&self, panel: &'p AnyPanel<U>) -> Option<&'p dyn ResourceIdentity<U>> {
        resource_of(panel, self.model)
    }
}

// The one that answers the links to the model's records, which a nested one doesn't.
fn resource_of<U: PanelUser>(panel: &AnyPanel<U>, model: TypeId) -> Option<&dyn ResourceIdentity<U>> {
    panel
        .resources()
        .find(|resource| resource.model() == model && resource.parent_model().is_none())
}

async fn find<R>(column: &'static str, codes: Vec<String>) -> laravel::Result<Vec<RecordLink>>
where
    R: ModelResource<Model: Model, User: PanelUser>,
{
    let user = halogen::user::<R::User>().await?;
    let panel = halogen::panel::<R::User>().await?;
    let Some(resource) = resource_of(&panel, TypeId::of::<R::Model>()) else {
        return Ok(Vec::new());
    };
    let table = <R::Model as Model>::META.table;
    let records = panel
        .scoped_query::<R::Model>(&user)?
        .filter(col(format!("{table}.{column}")).is_in(codes.clone()))
        .limit(MOST_FOUND)
        .get()
        .await?;
    // A database may take a code for one in another case, which this tells apart.
    let keys = records
        .iter()
        .filter(|record| codes.contains(&text_in(*record, column)))
        .map(|record| resource.record_key(&ErasedRecord::new(resource.slug(), record)))
        .collect::<laravel::Result<Vec<_>>>()?;
    let links = halogen::record_links(&user, <R::Model as Model>::META.morph, &keys).await?;
    Ok(links.into_iter().flatten().collect())
}

/// Answers the records that have a code and a page that the user may open.
pub(crate) struct FindByCode;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Scanned {
    code: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Found {
    records: Vec<FoundRecord>,
}

#[derive(PartialEq, Serialize)]
struct FoundRecord {
    title: String,
    label: String,
    url: String,
}

impl<U: PanelUser> PageHandler<LabelsPage<U>> for FindByCode {
    const NAME: &'static str = "scan";
    const OWNER: &'static str = "FindByCode";
    type Input = Scanned;
    type Output = Found;

    async fn handle(_user: &U, input: Scanned) -> laravel::Result<Found> {
        let mut records = Vec::new();
        let codes = twins(input.code.as_deref().unwrap_or_default().trim());
        if codes.is_empty() {
            return Ok(Found { records });
        }
        let plugin = halogen::plugin::<crate::Barcodes>().await?;
        for lookup in plugin.lookups() {
            for link in (lookup.find)(codes.clone()).await? {
                let Some(url) = link.url else { continue };
                let record = FoundRecord {
                    title: link.title,
                    label: link.model_label,
                    url,
                };
                if !records.contains(&record) {
                    records.push(record);
                }
            }
        }
        Ok(Found { records })
    }
}

/// The code and the other way to write it: a UPC-A is the EAN-13 that starts with 0, and scanners send either.
fn twins(code: &str) -> Vec<String> {
    if code.is_empty() || code.len() > LONGEST_CODE {
        return Vec::new();
    }
    let mut codes = vec![code.to_owned()];
    match code.strip_prefix('0') {
        Some(short) if code.len() == 13 && is_digits(code) => codes.push(short.to_owned()),
        _ if code.len() == 12 && is_digits(code) => codes.push(format!("0{code}")),
        _ => {}
    }
    codes
}

/// The Scan button of the top bar.
pub(crate) struct ScanButton;

impl HookComponent for ScanButton {
    const COMPONENT: &'static str = SCAN;
    type Props = ScanProps;
}

#[derive(Serialize)]
pub(crate) struct ScanProps {
    url: String,
    labels: ScanLabels,
    camera: Option<CameraLabels>,
}

#[derive(Serialize)]
struct ScanLabels {
    scan: String,
    title: String,
    code: String,
    searching: String,
    none: String,
    several: String,
    failed: String,
    close: String,
}

impl ScanProps {
    pub(crate) fn new(url: String) -> Self {
        Self {
            url,
            labels: ScanLabels {
                scan: lang::get!("Scan"),
                title: lang::get!("Scan a code"),
                code: lang::get!("Scan or type a code"),
                searching: lang::get!("Looking for :code"),
                none: lang::get!("Nothing here has the code :code."),
                several: lang::get!("Several records have the code :code."),
                failed: lang::get!("The search failed. Scan the code again."),
                close: lang::get!("Close"),
            },
            camera: CameraLabels::of_the_panel(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_upc_a_and_its_ean_13_are_one_code() {
        for (code, codes) in [
            ("036000291452", vec!["036000291452", "0036000291452"]),
            ("0036000291452", vec!["0036000291452", "036000291452"]),
            ("4006381333931", vec!["4006381333931"]),
            ("PN-204", vec!["PN-204"]),
            ("", vec![]),
        ] {
            assert_eq!(twins(code), codes);
        }
        assert!(twins(&"9".repeat(LONGEST_CODE + 1)).is_empty());
    }
}
