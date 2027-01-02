use std::fmt::Display;

use serde_json::Value;

use super::{AssertableHalogenPage, FRAMEWORK_PROPS, component_names};
use crate::schema::CELL_STATES;
use crate::schema::props::{SavedView, SavedViews};
use crate::{ModelColumn, ModelResource};

impl<R> AssertableHalogenPage<R> {
    /// Loads the records of a list whose table is [`lazy_loaded`](crate::table::Table::lazy_loaded),
    /// as its page asks for them right after it paints, and asserts on the page that then holds them
    /// beside the props it had. The page of a list that holds its records already is itself.
    ///
    /// ```ignore
    /// app.get("/admin/subscribers")
    ///     .acting_as(&editor)
    ///     .await
    ///     .assert_halogen()
    ///     .load_table()
    ///     .await
    ///     .assert_can_see_table_records([subscriber.id]);
    /// ```
    pub fn load_table(&self) -> impl Future<Output = Self> + Send + use<R> {
        let page = self.page.page();
        let deferred: Vec<String> = page.metadata.deferred_props.values().flatten().cloned().collect();
        let reload = deferred.iter().any(|prop| prop == "records").then(|| {
            let props: Vec<&str> = page
                .props
                .keys()
                .map(String::as_str)
                .filter(|name| !FRAMEWORK_PROPS.contains(name))
                .chain(deferred.iter().map(String::as_str))
                .collect();
            self.reload_only(&props)
        });
        let page = self.clone();
        async move {
            match reload {
                Some(reload) => reload.await,
                None => page,
            }
        }
    }

    /// Assert that the table shows the records whose route keys are `keys`: ids, or slugs when the
    /// model's route key is a slug.
    #[track_caller]
    pub fn assert_can_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            self.check(shown.contains(&key), || {
                format!("expected the table to show the record `{key}`, but it shows {shown:?}")
            });
        }
        self
    }

    /// Assert that the table doesn't show the records whose route keys are `keys`.
    #[track_caller]
    pub fn assert_can_not_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            self.check(!shown.contains(&key), || {
                format!("expected the table not to show the record `{key}`, but it shows {shown:?}")
            });
        }
        self
    }

    /// Assert the number of records that the table matches, which is the paginator's `total`.
    /// Simple and cursor pagination don't count the records, so on those tables it's the number of
    /// rows on the page.
    #[track_caller]
    pub fn assert_count_table_records(&self, count: usize) -> &Self {
        let actual = match self.page.prop("records.total").and_then(Value::as_u64) {
            Some(total) => total as usize,
            None => self.table_records().len(),
        };
        self.check(actual == count, || {
            format!("expected the table to have {count} records, but it has {actual}")
        })
    }

    /// Assert that the resource's table has the filter `name`, which reads `filter[name]`: a column's
    /// filter is named after the column, a relationship's after the relation, and a `QueryFilter`
    /// as it is constructed.
    #[track_caller]
    pub fn assert_table_filter_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.filters"));
        self.check(names.contains(&name), || {
            format!("expected the table to have the filter `{name}`, but it has {names:?}")
        })
    }
}

impl<R> AssertableHalogenPage<R> {
    /// The user's saved views of the list, as its Views menu lists them, each with its state through
    /// the table's whitelist, and whether the user may share theirs.
    ///
    /// # Panics
    ///
    /// When the list has no Views menu: its panel keeps no saved views, or its table is
    /// [`without_saved_views`](crate::table::Table::without_saved_views).
    #[track_caller]
    pub fn saved_views(&self) -> SavedViews {
        let views = self.expect("savedViews");
        if views.is_null() {
            self.fail("expected the list to have a Views menu, but its `savedViews` is null".to_owned());
        }
        serde_json::from_value(views.clone())
            .unwrap_or_else(|error| self.fail(format!("the prop `savedViews` doesn't read as one: {error}")))
    }

    /// The view named `name` among the user's saved views of the list.
    ///
    /// # Panics
    ///
    /// When the list has no Views menu, or the user may not apply a view of that name.
    #[track_caller]
    pub fn saved_view(&self, name: &str) -> SavedView {
        let views = self.saved_views().views;
        let names: Vec<&str> = views.iter().map(|view| view.name.as_str()).collect();
        match views.iter().find(|view| view.name == name) {
            Some(view) => view.clone(),
            None => self.fail(format!(
                "expected the saved view `{name}`, but the user's are {names:?}"
            )),
        }
    }

    /// Assert that the user may not apply a saved view named `name`: it is another user's, and
    /// private, or it is gone.
    #[track_caller]
    pub fn assert_saved_view_missing(&self, name: &str) -> &Self {
        let views = self.saved_views().views;
        self.check(views.iter().all(|view| view.name != name), || {
            format!("expected no saved view `{name}`, but the user may apply it")
        })
    }
}

impl<R: ModelResource> AssertableHalogenPage<R> {
    /// Assert that the resource's table has the column of `column`, a column of the resource's model:
    /// `assert_table_column_exists(Post::title)`.
    #[track_caller]
    pub fn assert_table_column_exists<C: ModelColumn<R::Model>>(&self, column: C) -> &Self {
        let name = column.name();
        let names = component_names(self.expect("resource.table.columns"));
        self.check(names.contains(&name), || {
            format!("expected the table to have the column `{name}`, but it has {names:?}")
        })
    }

    /// Assert that the resource's table has the computed column `name`, which
    /// `TextColumn::computed("name", ..)` named, as no column of the model does.
    #[track_caller]
    pub fn assert_computed_column_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.columns"));
        self.check(names.contains(&name), || {
            format!("expected the table to have the computed column `{name}`, but it has {names:?}")
        })
    }

    /// Assert that the cell of `column` is editable on the row of the record whose route key is `key`:
    /// `assert_cell_enabled(comment.id, Comment::status)`.
    #[track_caller]
    pub fn assert_cell_enabled<C: ModelColumn<R::Model>>(&self, key: impl Display, column: C) -> &Self {
        let (key, name) = (key.to_string(), column.name());
        let cell = self.cell(&key, column);
        self.check(cell["disabled"] != true, || {
            format!("expected the `{name}` cell of the record `{key}` to be editable, but it is read-only")
        })
    }

    /// Assert that the cell of `column` is read-only on the row of the record whose route key is
    /// `key`, as the column's `disabled_with` makes it.
    #[track_caller]
    pub fn assert_cell_disabled<C: ModelColumn<R::Model>>(&self, key: impl Display, column: C) -> &Self {
        let (key, name) = (key.to_string(), column.name());
        let cell = self.cell(&key, column);
        self.check(cell["disabled"] == true, || {
            format!("expected the `{name}` cell of the record `{key}` to be read-only, but it is editable")
        })
    }

    /// Assert that the cell of `column` shows `label` for its value on the row of the record whose
    /// route key is `key`, as a select over related records does.
    #[track_caller]
    pub fn assert_cell_label<C: ModelColumn<R::Model>>(&self, key: impl Display, column: C, label: &str) -> &Self {
        let (key, name) = (key.to_string(), column.name());
        let cell = self.cell(&key, column);
        self.check(cell["label"] == label, || {
            format!(
                "expected the `{name}` cell of the record `{key}` to show `{label}`, but its label is {}",
                cell["label"]
            )
        })
    }

    #[track_caller]
    fn cell<C: ModelColumn<R::Model>>(&self, key: &str, column: C) -> &Value {
        let name = column.name();
        self.assert_table_column_exists(column);
        self.assert_can_see_table_records([key]);
        let row = self.table_record_keys().iter().position(|shown| shown == key);
        row.map_or(&Value::Null, |row| &self.table_records()[row][CELL_STATES][name])
    }
}
