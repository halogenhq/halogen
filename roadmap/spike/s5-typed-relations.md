# S5: typed relations (2026-12-02)

- **Task:** S5/S5.1
- **Question:** can driver-free, generic Halogen code take a relation method such as `Post::comments`, reach `laravel::model::Relation<M>` and `R::Related` through public items only, and type `TextColumn::count(Post::comments)`, `RelationManager::new(User::posts)` and `SelectFilter::relationship(Post::user, User::name)`? Can it find the related resource by the related model rather than by a foreign-key string?
- **Tested against:** laravel-rust 0.1.2 (the version the workspace locks) and 0.1.4 (the latest on crates.io, per `cargo info laravel-rust`), with rustc 1.100.1. `laravel-rust-database/src/model/relation.rs` is byte-identical in 0.1.2, 0.1.3 and 0.1.4, and in the local `0.x` clone (`.claude/references/laravel-rust-framework`, at 0.1.3), so every line cited below holds in all four.
- **Result:** GO. All three forms compile and all four fail cases give spanned errors, on both versions. They use only public items: no `__relation` (`relation.rs:205-209`) and no `#[doc(hidden)]` item. **D21 stands as written, and T24.1, T25.2, T32.2 and T33.2 keep the relation-typed form.**

## Decision

`halogen` can't name `laravel::model::Relation` directly, because `laravel::model` only exists with the `database` feature (`laravel-rust/src/lib.rs:108-109`). S4 found the same about `Column`. The fix is the same as `ModelColumn`'s: a bridge trait in `halogen`, which the host implements from the `halogen::columns!(Post)` line it already writes.

```rust
// halogen, without a database driver
pub trait HasRelation<R> {
    type Related: 'static;
}

// one more impl in `halogen::columns!`, expanded in the host
impl<R: ::laravel::model::Relation<Post>> ::halogen::HasRelation<R> for Post {
    type Related = <R as ::laravel::model::Relation<Post>>::Related;
}
```

- **Halogen code reaches `R::Related` through the bridge.** Generic builder code writes `<M as HasRelation<R>>::Related`. The host's impl fixes that to `<R as Relation<M>>::Related`, a public trait and a public associated type (`relation.rs:121-123`).
- **The bridge is on the model, not on the relation.** `impl<R: Relation<Post>> HasRelation<Post> for R` is rejected in the host with E0210, because the uncovered `R` comes before the local `Post` (fail case `relation_side_bridge`). `impl<R: Relation<Post>> HasRelation<R> for Post` is allowed, because `Post` is local and comes first. There is one blanket impl per model, so two resources on one model don't clash, as with `columns!`.
- **Builders also bound `R: Fn(&M) -> Q + 'static`, which is plain `std`.** `Table::columns` and `Table::filters` take `impl IntoColumns<M, K>` and `impl IntoFilters<M, K>` (`crates/halogen/src/table/mod.rs:103-112`), so the table's `M` is still unknown when a builder call inside them is checked. Without the `Fn` bound, `SelectFilter::relationship(Post::user, Post::title)` inferred `Related = Post` from the title, then failed with ``E0271: type mismatch resolving `<Builder<User> as RelationQuery>::Related == Post` `` over the whole call. With the `Fn` bound, the compiler infers `M` from the relation method's own signature. `Related` is then known before the title is checked, and the error lands on `Post::title` (below).
- **The related resource is found by the related model.** Each builder stores `TypeId::of::<<M as HasRelation<R>>::Related>()`. The panel matches it against `Resource::model()`, which already exists (`crates/halogen/src/resource.rs:33-34`). This replaces matching on the foreign-key strings that `Resource::relationships()` returns today.
- **The relation's name comes from its path.** No public item gives it: `RelationKeys`, which holds the field name, is `#[doc(hidden)]` (`loaded.rs:223-228`), and so is `Model::__relation`. A builder therefore keys the relation by `TypeId::of::<R>()`, since every fn item has its own type. `#[halogen::resource]`, which already parses `Post::title`-style paths (`crates/halogen-macros/src/columns.rs`), reads `comments` from `Post::comments`. It emits one `RelationName::new(Post::comments, "comments")` per relation that the resource's builders take. A relation not written as a path has no name, and the panel reports it at boot, as S4's limitation 1 does for columns.
- **The generated host code names only public items:**
  - `Relation`, `Relation::Related` and `Relation::exists_where` (`relation.rs:121-178`);
  - `Builder::with` and `Builder::with_count` (`relation.rs:669`, `689`);
  - `Builder::create` on a relation's query, which fills the foreign key (`create.rs:797`);
  - `Model::META` and `Model::Key`;
  - `halogen::decode_key`.

## The three forms

| Form | Halogen bound | What the host runs | Result |
|---|---|---|---|
| `TextColumn::count(Post::comments)` | `R: Fn(&M) -> Q + 'static, M: HasRelation<R>` | `Post::query().with_count(Post::comments)`. The count is read as `post.comments.count()` (`loaded.rs:657`), or serialized as `comments_count` (`loaded.rs:259`) | **Compiles.** The related resource is `comments`, found by `Comment`'s `TypeId` |
| `RelationManager::new(User::posts)` | `R: Fn(&M) -> Q + 'static, M: HasRelation<R, Related = N>`, giving `RelationManager<User, Post>`, whose `columns` take `TextColumn<Post>` | Lists with `User::posts(&user)`, the relation method itself. Creates with `User::posts(&user).create().title(..)`, which sets `user_id` | **Compiles.** The manager's columns are typed by the related model |
| `SelectFilter::relationship(Post::user, User::name)` | The above, plus `T: ModelColumn<<M as HasRelation<R>>::Related>, T::Value: Searchable` | Filters with `Post::user.exists_where(<User as Model>::META.key.eq(key))`. Options come from `User::query()`, with `User` taken from the title's path, which the bound has checked is the related model | **Compiles.** `Post::title` as the title is a spanned error |

## Compile-fail cases

| Case | Error |
|---|---|
| `title_column_of_another_model`: `SelectFilter::relationship(Post::user, Post::title)` | E0277 ``Column<Post, String>` isn't a column of `User` ``, spanned on `Post::title`, with the note "a relationship's title is a column of its related model". The message is the `#[diagnostic::on_unimplemented]` that the spike adds to its `ModelColumn` copy, which `halogen::ModelColumn` should adopt. Without it, rustc says ``the trait bound `Column<Post, String>: ModelColumn<User>` is not satisfied`` at the same span |
| `relation_of_another_model`: `TextColumn::count(User::posts)` in a `Table<Post>` | E0271 ``expected `TextColumn<Post>`, found `TextColumn<User>` ``, spanned on the column list. In `halogen` it would be `IntoColumns`' own message, as in `crates/halogen/tests/ui/column_of_another_model.stderr` |
| `manager_column_of_another_model`: `RelationManager::new(User::posts).columns([TextColumn::new(User::name)])` | E0271 ``expected `TextColumn<Post>`, found `TextColumn<User>` ``, spanned on the list |
| `relation_side_bridge`: `impl<R: Relation<Post>> AsRef<Post> for R` | E0210 `type parameter R must be used as an argument to some local type`. `AsRef<Post>` stands in for a foreign `HasRelation<Post>`; this is why the bridge is on the model |

## Consequences for the phases

- **T24.1:**
  - `TextColumn::count(Post::comments)` has the shape above. The macro eager-loads with `with_count` and projects `record.comments.count()` into the R2.4 row struct as `comments_count`. It reads the field from the path, so a model's `serde(rename_all)` doesn't change the key.
  - `TextColumn::relationship(Post::user, User::name)` has the same bounds as `SelectFilter::relationship`.
- **T25.2:**
  - The relationship filter is named after the relation, as in `filter[user]=3`, not `filter[user_id]`. It filters with a correlated `exists` on the related key, because the foreign key's name isn't public. On Postgres that is a semi-join on the related table's primary key.
  - In `Resource::relationships()`, a filter's entry is keyed by its relation's name, with the related model's `TypeId`. A form select's entry keeps its foreign-key column (T28.2).
- **P9 (`#[halogen::relation_manager(relationship = User::posts)]`):**
  - The owner's records come from `User::posts(&owner)`, and creates from `User::posts(&owner).create()`, which fills the owner key. Neither needs the foreign key.
  - `#[belongs_to_many]` returns a `ManyToMany`. It is a `RelationQuery` (`relation.rs:365-371`), so `Related` works, but attach and detach go through its own API.
- **T32.2:** `Repeater::has_many(Post::comments)` types its `Form<Comment>` from `Related`, through `M: HasRelation<R, Related = N>` as `RelationManager` does. New children are created with `post.comments().create()`. The `Comment::post_id` fallback isn't needed.
- **T33.2:** `TextEntry::relationship(Post::user, User::name)` has the same bounds as `SelectFilter::relationship`.
- **T28.2 is unchanged:** `Select::relationship(Post::user_id, User::name)` writes a column, so it keeps the foreign-key form (D21).
- **`halogen` changes when P24 adopts this:**
  - `HasRelation` and the extra impl in `columns!`;
  - the `on_unimplemented` message on `ModelColumn`;
  - `RelationName`;
  - the related-model lookup in the panel.

## Limitations

1. **`#[morph_to]` relations aren't `Relation<M>`.** They return a `MorphQuery`, which isn't a `RelationQuery` (`relation.rs:329-372`), so the builders reject them at compile time. Morph columns need their own form, which is outside v1's relation scope.
2. **Any `Fn(&M) -> Builder<N>` passes the type check.** `Relation<M>` is implemented for every such function, and laravel-rust panics when a query uses one that `#[model]` didn't generate (`relation.rs:116-120`). The macro only takes relations written as paths, and the name lookup misses anything else, so a closure fails at boot rather than at query time.
3. **Names come from paths only.** This is the same rule as S4's limitation 1 for columns.
4. **A relation of another model is reported at the list, not at the relation.** M is inferred from the relation method, so the mismatch shows up where the builder joins the table. `IntoColumns`' and `IntoFilters`' messages already say which model is expected.

## Where it lives now

P24 (T24.1) landed the bridge, and removed the spike's workspace (D36). Its evidence lives on in the code that replaced it:

- **The bridge:** `HasRelation` and the extra impl in `halogen::columns!` are in [`crates/halogen/src/model_column.rs`](../../crates/halogen/src/model_column.rs), as above. `ModelColumn` adopted the spike's `on_unimplemented` message, worded for any related column: "a relationship's column is a column of its related model".
- **Names:** a relation column's name holds its relation's name, as in `user__name` and `comments_count`, the keys laravel-rust serializes aggregates under. The spike's `RelationName` gave a relation only its name. A table column's name is a `&'static str`, which its sort, search and filter whitelists hold, so the macro emits the whole name instead: one `RelationKey::new(Post::comments, RelationValue::Count, "comments_count")` per relation column, keyed by the relation method's `TypeId` and the value the column shows. `#[halogen::resource]` builds its table with `Table::with_relation_keys`, which names each relation column as it is added. A relation column of any other table has no name, and panics there, at boot.
- **Columns:** `TextColumn::relationship`, `count`, `exists`, `sum` and `avg` are in [`crates/halogen/src/table/columns/text_column.rs`](../../crates/halogen/src/table/columns/text_column.rs), bounded as the three forms above. Their `S` parameter types what the table can do with them: `Related` sorts and searches, `Counted` sorts, and `Aggregated` does neither.
- **Host code:** `relations` in [`crates/halogen-macros/src/resource.rs`](../../crates/halogen-macros/src/resource.rs) generates it, naming only public items:
  - loads with `Builder::with`, `with_count`, `with_exists`, `with_sum` and `with_avg` (`relation.rs:669-811`), only for the relation columns that the user's table shows;
  - reads each value from the relation field, as in `post.comments.count()` and `post.user.try_loaded()`, into the row struct's field of the column's name;
  - searches a relationship's text column with `Relation::exists_where`;
  - sorts by a relationship's column through a left join on the `#[belongs_to]` relation's foreign key, which `Meta::columns` names through `Field::relations`, and by a count through `Relation::count`. The panel checks at boot that a sortable relationship column has a `#[belongs_to]` relation, and that a cursor-paginated table sorts by neither a count nor a relationship column that can be NULL.
- **Tests:** the unit tests of `text_column.rs`; `crates/halogen-macros/tests/rows.rs` for the row fields, the names and the boot checks; the compile-fail cases `relationship_column_of_another_model`, `relationship_column_searchable_on_a_timestamp` and `aggregate_column_sortable` in `crates/halogen-macros/tests/ui`; and the demo's `examples/demo/tests/admin_relationship_columns.rs`, whose posts table shows the author's name, sortable and searchable, and the comment count.
- **Filters:** `SelectFilter::relationship(Post::user, User::name)` (T25.2) in [`crates/halogen/src/table/filters/select_filter.rs`](../../crates/halogen/src/table/filters/select_filter.rs) is named after its relation, as `filter[user]=3`. `#[halogen::resource]` reads the relation and the related model from the paths, keys the filter's entry in `Resource::relationships()` by the relation's name with the related model's `TypeId`, and filters with `Relation::exists_where` on the related key, or `!Relation::exists` for the empty option. The compile-fail case `relationship_filter_titled_by_another_model` records the title's error.
- **Repeater:** `Repeater::has_many(Meetup::agenda_items)` (T32.2) in [`crates/halogen/src/form/fields/repeater_relationship.rs`](../../crates/halogen/src/form/fields/repeater_relationship.rs) takes the same bounds, and creates new related records with `meetup.agenda_items().create()`. The macro reads the relation and the item columns from the `schema` closure's paths.
- **Still to adopt:** `TextEntry::relationship` (T33.2). It takes the same bounds; the fail cases above record its errors.
