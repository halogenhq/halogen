use std::collections::HashSet;
use std::marker::PhantomData;

use serde_json::Value;

use super::select::Select;
use crate::Resource;
use crate::form::{Field, FormValue, field};
use crate::model_column::{HasKey, HasQuery, KeyOf, Marker, ModelColumn, Searchable};
use crate::resource::RecordOptions;
use crate::schema;

// A tree reads every record, which stay few where records nest, such as categories.
const TREE_OPTIONS_LIMIT: u64 = 1000;

/// A choice of a record of a related model `R` whose records nest under each other, such as a
/// category under its parent, shown as a tree that the user expands, which [`Select::tree`] makes.
/// It writes the chosen record's key, as a [`Select::relationship`] does, and offers and checks the
/// records as one does.
///
/// ```ignore
/// Select::tree(Category::parent_id, Category::name, Category::parent_id).ignore_record()
/// ```
pub struct TreeSelect<M, V, R> {
    pub(super) spec: TreeSelectSpec,
    model: Marker<(M, V, R)>,
}

pub(super) struct TreeSelectSpec {
    pub(super) field: Field,
    expanded: bool,
}

impl<M, V, R> std::fmt::Debug for TreeSelect<M, V, R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TreeSelect")
            .field("expanded", &self.spec.expanded)
            .finish_non_exhaustive()
    }
}

impl<M, V: FormValue, R> Select<M, V, R> {
    /// A tree of the records of a related model, `R`, whose records nest: `key` is this model's
    /// foreign key column, which holds a key of `R`, `title` the related model's text column that
    /// labels each record, and `parent` the related model's column that holds the key of the record
    /// each one sits under, as in `Select::tree(Post::category_id, Category::name, Category::parent_id)`.
    /// `#[halogen::resource]` reads the related model from `title` and checks the relationship as it
    /// does for [`relationship`](Self::relationship).
    ///
    /// The tree shows the records that the related model's resource lets the user see, at most a
    /// thousand, ordered by title under each parent. A record whose parent the tree leaves out, such
    /// as the record being edited with [`ignore_record`](TreeSelect::ignore_record), is left out
    /// with everything under it.
    pub fn tree<K, T, P>(key: K, title: T, parent: P) -> TreeSelect<M, V, R>
    where
        K: ModelColumn<M, Value = V>,
        T: ModelColumn<R>,
        T::Value: Searchable,
        P: ModelColumn<R>,
        R: HasKey,
        V: KeyOf<R::Key>,
        P::Value: KeyOf<R::Key>,
    {
        let mut field = Field::new(key.name(), V::NULLABLE);
        field.set_json_schema(V::json_schema);
        if !V::NULLABLE {
            field.set_needs_choice();
        }
        let mut options = RecordOptions::new(title.name(), TREE_OPTIONS_LIMIT).of_model::<R>();
        options.set_parent(parent.name());
        field.set_relationship(options);
        TreeSelect {
            spec: TreeSelectSpec { field, expanded: false },
            model: PhantomData,
        }
    }
}

impl<M, V, R> TreeSelect<M, V, R> {
    /// Starts with every branch expanded, rather than only those above the chosen record.
    pub fn expanded(mut self) -> Self {
        self.spec.expanded = true;
        self
    }
}

impl<M, V, R: HasQuery> TreeSelect<M, V, R> {
    /// Narrows the records that the tree offers, and that a write may choose, as [`Select::scope`] does.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(R::Query) -> R::Query + Send + Sync + 'static,
    {
        self.spec.options_mut().set_scope(scope);
        self
    }

    /// Narrows the records for the panel's user, as [`Select::query_with`] does.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, modify: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(R::Query, &U) -> R::Query + Send + Sync + 'static,
    {
        self.spec.options_mut().set_modify_query(modify);
        self
    }
}

impl<M: HasQuery, V> TreeSelect<M, V, M> {
    /// Leaves the record being edited out of a tree of the form's own model, such as a category's
    /// parent, with the records under it, so that no record nests under itself, and keeps a write
    /// from choosing any of them. The write checks the chosen record's ancestry on the server, in
    /// the save's transaction, which a resource with a tree always runs its updates in.
    pub fn ignore_record(mut self) -> Self {
        self.spec.options_mut().set_ignore_record();
        self
    }
}

impl TreeSelectSpec {
    fn options_mut(&mut self) -> &mut RecordOptions {
        self.field
            .relationship_mut()
            .expect("a tree of a related model's records has its relationship")
    }

    fn to_builtin(&self) -> schema::TreeSelect {
        let options = self
            .field
            .relationship()
            .expect("a tree of a related model's records has its relationship");
        schema::TreeSelect {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            relationship: schema::Relationship {
                title_attribute: options.title().into(),
                preload: true,
                ignore_record: options.is_ignoring_record(),
            },
            expanded: self.expanded,
        }
    }
}

field!(TreeSelect<V, R>, TreeSelectSpec);

// Locks each record of the walk, so that a save that reparents one of them waits for this write or fails, and two saves
// can't close a loop between them.
pub(crate) async fn nests_under<U>(
    resource: &dyn Resource<U>,
    options: &RecordOptions,
    key: &Value,
) -> laravel::Result<bool> {
    let (Some(parent), Some(record)) = (options.parent(), options.except()) else {
        return Ok(false);
    };
    let mut key = key.clone();
    let mut seen = HashSet::new();
    while !key.is_null() && seen.insert(key.to_string()) && seen.len() as u64 <= TREE_OPTIONS_LIMIT {
        let Some((route_key, above)) = resource.reads().tree_node(parent, &key).await? else {
            return Ok(false);
        };
        if route_key == record {
            return Ok(true);
        }
        key = above;
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::FormComponentSpec;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_tree_reads_its_records_with_their_parents() {
        let tree = Select::tree(Post::ID, Post::TITLE, Post::ID).ignore_record().expanded();
        let schema: Value = serde_json::to_value(tree.spec.to_schema()).unwrap();
        assert_eq!(schema["component"], "TreeSelect");
        assert_eq!(
            schema["relationship"],
            json!({ "titleAttribute": "title", "preload": true, "ignoreRecord": true })
        );
        assert_eq!(schema["expanded"], true);
        let options = tree.spec.field.relationship().unwrap();
        assert_eq!(options.limit(), TREE_OPTIONS_LIMIT);
    }
}
