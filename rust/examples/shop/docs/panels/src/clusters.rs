//! The samples of docs/rust/panels/clusters.md.

pub mod assign_members {
    //#region panels/clusters/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Icon, Panel};
    use halogen_react::React;

    use crate::admin::clusters::CatalogCluster;
    use crate::models::{Category, CategoryPolicy, Product, ProductPolicy, User};
    use crate::policies::AdminPolicy;

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        cluster = CatalogCluster,
        navigation_icon = Icon::Package,
        navigation_sort = 1,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
        // …
    }

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        cluster = CatalogCluster,
        navigation_icon = Icon::FolderTree,
        navigation_sort = 2,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
    }

    fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
    }
    //#endregion panels/clusters/2
}

pub mod add_custom_page_dashboard {
    //#region panels/clusters/3
    use std::future::Future;

    use halogen::PanelPage;
    use halogen::cluster::ClusterInfo;
    use halogen::custom::CustomPage;
    use halogen::i18n::Label;
    use laravel::auth::{Ability, Access};

    use crate::admin::clusters::CatalogCluster;
    use crate::models::{ProductPolicy, User};

    /// The count that the team walks the shelves with.
    pub struct StockCountPage;

    impl PanelPage for StockCountPage {
        type User = User;
        const SLUG: &'static str = "stock-count";
        const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<CatalogCluster>());

        fn title() -> Label {
            "Stock count".into()
        }
    }

    impl CustomPage for StockCountPage {
        type Props = ();
        type Query = ();

        const COMPONENT: &'static str = "StockCount";

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(ProductPolicy::view_any, Some(user), ())
        }

        async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
            Ok(())
        }
    }
    //#endregion panels/clusters/3
}

pub mod file_registration_cluster {
    //#region panels/clusters/4
    use halogen::ResourceConfiguration;
    use halogen::cluster::ClusterInfo;

    /// Where the application files the plugin's resource: the cluster that it gives the
    /// plugin.
    #[derive(Default)]
    pub struct Placement {
        cluster: Option<ClusterInfo>,
    }

    impl ResourceConfiguration for Placement {
        fn cluster(&self) -> Option<ClusterInfo> {
            self.cluster
        }
    }
    //#endregion panels/clusters/4
}

pub mod order_sub_navigation {
    //#region panels/clusters/5
    use halogen::{Panel, SubNavigationPosition};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .sub_navigation_position(SubNavigationPosition::Top)
    }
    //#endregion panels/clusters/5
}

pub mod show_counts_cluster {
    //#region panels/clusters/6
    use halogen::{Badge, Color, NavigationItem, Panel};
    use halogen_react::React;

    use crate::admin::clusters::CatalogCluster;
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .navigation_item(NavigationItem::cluster::<CatalogCluster>().badge_with(
                |user: User| async move {
                    let low = ProductResource::scoped_query(&user)?
                        .filter(Product::stock.le(5))
                        .count()
                        .await?;
                    Ok((low > 0).then(|| {
                        Badge::new(low)
                            .color(Color::Danger)
                            .tooltip("Products low on stock")
                    }))
                },
            ))
    }
    //#endregion panels/clusters/6
}
