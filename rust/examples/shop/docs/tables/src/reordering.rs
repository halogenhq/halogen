//! The samples of docs/tables/reordering.md.

pub mod make_table_reorderable {
    //#region tables/reordering/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns((TextColumn::new(Category::name),))
                .without_pagination()
                .default_sort(Category::position, SortDirection::Asc)
                .reorderable(Category::position)
        }
    }
    //#endregion tables/reordering/1
}

pub mod decide_who_may_reorder {
    //#region tables/reordering/2
    use laravel::auth::{Access, policy};

    use crate::models::{User, keeps_catalog};

    pub struct CategoryPolicy;

    #[policy]
    impl CategoryPolicy {
        pub fn reorder(user: &User) -> Access {
            keeps_catalog(user)
        }
    }
    //#endregion tables/reordering/2
}

pub mod count_positions_down {
    //#region tables/reordering/3
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::*;

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Desc)
            .reorderable(Category::position)
            .reorder_direction(SortDirection::Desc)
    }
    //#endregion tables/reordering/3
}

pub mod run_code_around_write {
    use halogen::Notification;
    use halogen::form::{Form, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::{Category, CategoryPolicy, User};

    #[halogen::resource(model = Category, policy = CategoryPolicy)]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name),))
        }
        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns((TextColumn::new(Category::name),))
                .without_pagination()
                .default_sort(Category::position, SortDirection::Asc)
                .reorderable(Category::position)
        }
        //#region tables/reordering/4
        async fn before_reorder(
            categories: &[Category],
            _user: &User,
        ) -> laravel::Result<()> {
            match categories.first() {
                Some(first) if first.parent_id.is_some() => Err(laravel::abort_with(
                    403,
                    "The store's menu opens with a top-level category.",
                )),
                _ => Ok(()),
            }
        }

        async fn after_reorder(
            categories: &[Category],
            _user: &User,
        ) -> laravel::Result<()> {
            if let Some(first) = categories.first() {
                Notification::new(format!("{} opens the store's menu", first.name))
                    .send()?;
            }
            Ok(())
        }
        //#endregion tables/reordering/4
    }
}

pub mod show_same_order_store {
    //#region tables/reordering/5
    use crate::models::Category;

    async fn menu() -> laravel::Result<Vec<Category>> {
        Category::query()
            .order_by(Category::position.asc())
            .get()
            .await
    }
    //#endregion tables/reordering/5
}
