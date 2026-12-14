//#region resources/global-search/9
use halogen::custom::BoxFuture;
use halogen::global_search::GlobalSearchProvider;
use halogen::i18n::Label;
use halogen::schema::GlobalSearchResult;

use crate::models::User;

/// The pages of the team's handbook, which lives on its own site.
pub struct Handbook;

const PAGES: [(&str, &str); 3] = [
    (
        "Packing fragile orders",
        "https://handbook.example.com/packing",
    ),
    (
        "Refunds and returns",
        "https://handbook.example.com/refunds",
    ),
    ("Shipping rates", "https://handbook.example.com/shipping"),
];

impl GlobalSearchProvider<User> for Handbook {
    fn id(&self) -> &'static str {
        "handbook"
    }

    fn label(&self) -> Label {
        "Handbook".into()
    }

    fn results<'a>(
        &'a self,
        _user: &'a User,
        search: &'a str,
    ) -> BoxFuture<'a, Vec<GlobalSearchResult>> {
        let search = search.to_lowercase();
        Box::pin(async move {
            Ok(PAGES
                .iter()
                .filter(|(title, _)| title.to_lowercase().contains(&search))
                .map(|(title, url)| GlobalSearchResult {
                    title: (*title).to_owned(),
                    url: (*url).to_owned(),
                    ..GlobalSearchResult::default()
                })
                .collect())
        })
    }
}
//#endregion resources/global-search/9
