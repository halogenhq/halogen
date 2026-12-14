use halogen::macro_support::HasKey;
use halogen::{HasTenants, Tenant};
use laravel::routing::RouteModel;
use laravel::url::RouteParam;
use serde::Serialize;

use super::User;

pub const PUBLISHER: User = {
    let mut editor = super::EDITOR;
    editor.works_for_anvil = true;
    editor
};

#[derive(Debug, Clone, Serialize)]
pub struct Publication {
    pub id: i64,
    pub slug: &'static str,
    pub name: &'static str,
}

pub const FORGE: Publication = Publication {
    id: 1,
    slug: "forge",
    name: "The Forge",
};
pub const ANVIL: Publication = Publication {
    id: 2,
    slug: "anvil",
    name: "The Anvil",
};

impl RouteModel for Publication {
    const PARAMETER: &'static str = "tenant";
    type Key = String;

    async fn find(slug: String) -> laravel::Result<Option<Self>> {
        Ok([FORGE, ANVIL].into_iter().find(|publication| publication.slug == slug))
    }
}

impl RouteParam for Publication {
    fn to_route_param(&self) -> String {
        self.slug.to_owned()
    }
}

impl HasKey for Publication {
    type Key = i64;

    const KEY_COLUMN: &'static str = "id";
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.to_owned()
    }
}

impl HasTenants<Publication> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok(if self.works_for_anvil {
            vec![FORGE, ANVIL]
        } else {
            vec![FORGE]
        })
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(publication.id == FORGE.id || (self.works_for_anvil && publication.id == ANVIL.id))
    }
}
