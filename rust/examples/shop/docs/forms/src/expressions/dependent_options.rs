//! The samples of docs/forms/conditional-fields.md.

pub mod query_database_options {
    //#region forms/expressions/dependent-options-2
    use crate::models::Category;

    /// The categories under `parent`, by name.
    async fn subcategories(parent: i64) -> laravel::Result<Vec<(i64, String)>> {
        let categories = Category::query()
            .filter(Category::parent_id.eq(parent))
            .order_by(Category::name.asc())
            .get()
            .await?;
        Ok(categories
            .into_iter()
            .map(|category| (category.id, category.name))
            .collect())
    }
    //#endregion forms/expressions/dependent-options-2
}
