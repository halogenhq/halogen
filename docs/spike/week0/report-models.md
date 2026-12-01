# models + query builder for a generic, runtime-driven CRUD resource

Everything S3 needs for reads is public and supports runtime input. `User::query()` returns the public `laravel::db::Builder<User>`. You can filter it with untyped `db::col("x")` conditions (eq/ne/lt/like/contains/is_in/is_null, combined with `&`, `|` and `db::any`), sort it with `col(x).order("asc".parse::<Direction>()?)`, and run it with `.count()`, `.find(key)`, `.paginate(n).page(p)`, `.simple_paginate` or `.cursor_paginate`. `Paginator<T>` serializes to JSON in Laravel's shape (data, current_page, last_page, total, links...), and `.map()` turns it into `Paginator<serde_json::Value>`.

Converting a row to JSON: `#[model]` derives `Serialize`, and `#[serde(skip)]` on User.password and User.remember_token keeps them out. `serde_json::to_value(&user)` is the safe path. Do not use `M::META.columns[i].value`: it returns a `db::Value` that does not implement Serialize, and it includes the password hash.

Writes:
- **Typed path (recommended for S3):** a `#[laravel::input(fills = User)]` struct with `Sometimes<T>` fields, then `User::create().fill(form)` or `user.update().fill(form)`. This runs hooks and events and hashes a `String` into the `PasswordHash` column. Unknown JSON keys are ignored, and that is the whitelist. There is no "fillable"/"hidden" config: what is writable is the set of Fill struct fields, and what is hidden is whatever has `#[serde(skip)]`.
- **Untyped path:** `db::Values::new().set(col, value)`. Updates go through `Builder<M>::update_values` or `model.update_values`, which set `updated_at` but skip hooks and events. Inserts only exist on a model-less `db::table(..)`, via `insert`/`insert_get_id`, which do not set timestamps, run no hooks or events, and do no hashing.
- **Delete:** `User::find_or_fail(k).await?.delete()` runs the `deleting` hook and the `Deleted` event. `Builder<M>::delete()` skips both.

Key pitfall: `serde_json::Value` converts into `db::Value::Json`, not a scalar. On the host's Postgres, any runtime JSON value must be turned into a typed `db::Value` for its column first (i64, String, bool, Timestamp, or a typed None).

Introspection: `AnyConnection::schema().columns(table)` returns `Vec<schema::Column{name, type_name: String, nullable, default, auto_increment, comment}>`. The type is a raw DB type string, not an enum.

Connection: model queries find the default connection on their own from the application context (`On::Default` → `db::manager()`), so handlers need no connection. For introspection use `db::default_connection()?`.

Avoid these `#[doc(hidden)]` items: `laravel::model::{CreateBuilder, UpdateBuilder, MassUpdateBuilder, Assignments, FillTarget, __query, __delete, __update_values, query::*, write::*}`, `Column::get`, `Fill::__fill` (so implement Fill only via the derive), `Builder::new` / `Builder.on`, `Model::__*`, and the facade re-export `db::values!`. The `db::values!` macro is hidden even though the docs use it, so prefer `Values::new().set()`.

## APIs
- **Model trait** @ laravel-rust-database-0.1.2/src/model/mod.rs:109-152
```
pub trait Model: Hooks + FromRow + FillTarget<Values = Assignments<Self>> + Clone + Send + Sync + Sized + 'static { type Key: ModelKey; const META: Meta<Self>; type Create: From<CreateBuilder<Self>> + Into<CreateBuilder<Self>> + IntoFuture<Output = crate::Result<Self>> + Send; type MassUpdate: From<MassUpdateBuilder<Self>> + IntoFuture<Output = crate::Result<u64>> + Send; #[doc(hidden)] fn __relation(..); #[doc(hidden)] fn __inverse(..); #[doc(hidden)] fn __connection(&self) -> &__Connection; #[doc(hidden)] fn __without_relations(&self) -> Self; #[doc(hidden)] fn __replicate(..); }
```
Has hidden required methods, so only #[model] can implement it. Not object-safe, because of its associated const and types. Halogen must wrap it in its own DynResource. Re-exported as laravel::model::Model.
- **Meta<M>** @ laravel-rust-database-0.1.2/src/model/mod.rs:155-180
```
pub struct Meta<M: Model> { pub name: &'static str, pub table: &'static str, pub morph: &'static str, pub connection: Option<&'static str>, pub key: Column<M, M::Key>, pub route_key: &'static str, pub columns: &'static [Field<M>], pub created_at: Option<Stamp<M>>, pub updated_at: Option<Stamp<M>>, pub keep_ciphertexts: fn(&mut M, &M) }
```
Read through <User as Model>::META, or User::META with `use laravel::model::Model`. Has no hidden/fillable/type information.
- **Field<M>** @ laravel-rust-database-0.1.2/src/model/mod.rs:183-198
```
pub struct Field<M> { pub name: &'static str, pub field: &'static str, pub value: for<'a> fn(&'a M) -> Value<'a>, pub required: bool, pub relations: &'static [&'static str] }
```
`required` = !Option && !#[default] && not the key && not created_at/updated_at (model-macros model.rs:1048-1054). `value` returns db::Value, which is not Serialize, and it also returns the password hash. Use it only for metadata or validation, never for JSON output.
- **ModelKey / KeySource** @ laravel-rust-database-0.1.2/src/model/mod.rs:272-288
```
pub trait ModelKey: Clone + Eq + Hash + fmt::Debug + fmt::Display + Decode + IntoExpr + Serialize + DeserializeOwned + Send + Sync + 'static { fn source() -> KeySource<Self>; }
```
DeserializeOwned lets a generic resource parse the key from JSON: serde_json::from_value::<M::Key>(..). ComparableTo<T> for T (model/column.rs:623) lets M::Key go straight into find().
- **User::query (generated)** @ laravel-rust-model-macros-0.1.2/src/model.rs:653-655
```
#vis fn query() -> ::laravel::db::Builder<Self>
```
Other generated items: all, find(key: impl ComparableTo<Key>), find_or_fail, find_many, first_where(condition), create() -> UserCreate, destroy(keys) -> u64, insert, upsert, update(&mut self) -> UserUpdate<'_>, update_values(&mut self, db::Values) (no hooks; reloads the model), delete(self) -> Result<()>, delete_quietly, fresh, refresh (model.rs:657-899).
- **Builder<M>** @ laravel-rust-database-0.1.2/src/db/builder.rs:160-176
```
#[must_use] pub struct Builder<M = ()> { #[doc(hidden)] pub on: On, .. }
```
Send + 'static; Clone. Clause methods for every M (builder.rs:345-760): filter(self, impl IntoCondition) (accepts Option<C>; None adds nothing), order_by(self, impl Into<Order>), latest/oldest, limit(u64), offset(u64), for_page(page, per_page), unordered(), when(bool, f), when_some(Option<V>, f), connection(name), distinct(), join/left_join.
- **Builder<M>::filter** @ laravel-rust-database-0.1.2/src/db/builder.rs:511
```
pub fn filter(mut self, condition: impl IntoCondition) -> Self
```
Each call is ANDed and wrapped in its own parentheses, so an OR group inside one call cannot escape it.
- **Builder<M>::order_by** @ laravel-rust-database-0.1.2/src/db/builder.rs:532
```
pub fn order_by(mut self, order: impl Into<Order>) -> Self
```
Order: From<&str>, From<String> (asc), From<Expr> (asc).
- **db::col** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:25
```
pub fn col(name: impl AsRef<str>) -> Expr
```
Always quoted, so it cannot inject SQL, but the column must still be whitelisted (queries.md:208). Accepts table.column and json->path.
- **Expr comparison ops** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:690-880
```
pub fn eq(self, other: impl IntoExpr) -> Condition; ne; lt; le; gt; ge; pub fn is_in(self, list: impl IntoList) -> Condition; is_not_in; pub fn is_null(self) -> Condition; is_not_null; between(low, high); pub fn like(self, pattern: impl IntoExpr) -> Condition; like_case_sensitive; pub fn starts_with(self, text: impl AsRef<str>) -> Condition; ends_with; contains
```
There is no separate ilike. On Postgres, like compiles to `expr::text ilike $n` (compile.rs:532-541), so it also works on non-text columns. contains/starts_with escape % _ \.
- **Expr::asc/desc/order** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:1146-1160
```
pub fn asc(self) -> Order; pub fn desc(self) -> Order; pub fn order(self, direction: Direction) -> Order
```

- **Direction** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:1905-1925
```
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum Direction { Asc, Desc } impl FromStr for Direction { type Err = crate::Error; }
```
Parsing is case-insensitive. Anything other than asc/desc gives abort_with(400).
- **db::any / db::all** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:303-325
```
pub fn any(conditions: impl IntoIterator<Item: IntoCondition>) -> Condition; pub fn all(conditions: impl IntoIterator<Item: IntoCondition>) -> Condition
```
any([]) matches no rows, so guard it with when(!terms.is_empty()). Condition supports & | ! &= |=.
- **db::search (full text)** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:145
```
pub fn search(columns: impl IntoIterator<Item: IntoColumn>, terms: impl Into<String>) -> Search
```
Needs a full-text index and fails on SQLite. For admin search, prefer any(cols.map(|c| col(c).contains(term))).
- **Column<M,T>** @ laravel-rust-database-0.1.2/src/model/column.rs:101-290
```
pub struct Column<M, T> {..}; pub const fn name(&self) -> &'static str; pub fn expr(self) -> Expr; pub fn asc(self) -> Order where T: Decode; pub fn desc(self) -> Order where T: Decode; eq/ne/lt/..(impl ComparableTo<T>)
```
expr() gives the table-qualified column. Column::get and __new are #[doc(hidden)].
- **Builder<M: Model>::get/first/find/find_or_fail/find_many** @ laravel-rust-database-0.1.2/src/model/query.rs:189,369,381,395
```
pub fn get(&self) -> impl Future<Output = Result<Vec<M>>> + Send + use<M>; pub fn find<K: ComparableTo<M::Key>>(&self, key: K) -> impl Future<Output = Result<Option<M>>> + Send + use<M, K>; pub fn find_or_fail<K: ComparableTo<M::Key>>(&self, key: K) -> impl Future<Output = Result<M>> + Send + use<M, K>
```
find_or_fail fails with ModelNotFound, which is a 404.
- **Builder<M>::count** @ laravel-rust-database-0.1.2/src/db/builder/execute.rs:360
```
pub fn count(&self) -> impl Future<Output = Result<u64>> + use<M>
```
Also has exists, min, max, sum, avg.
- **Builder<M: Model>::paginate** @ laravel-rust-database-0.1.2/src/model/query.rs:223
```
pub fn paginate(&self, per_page: u64) -> Paginate<Paginator<M>>
```
Runs a count, then fetches the page. per_page 0 is treated as 1. Also simple_paginate(per_page) -> Paginate<SimplePaginator<M>> (:239) and cursor_paginate(per_page) -> Paginate<CursorPaginator<M>> (:280). Cursor pagination with no order_by orders by the key, and it fails on Option-typed order columns.
- **Paginate<P>** @ laravel-rust-database-0.1.2/src/pagination/mod.rs:676-745
```
pub struct Paginate<P>; impl<T> Paginate<Paginator<T>> { pub fn page(mut self, page: impl Into<Option<u64>>) -> Self; pub fn page_name(mut self, name: impl Into<String>) -> Self } impl<P: Send + 'static> IntoFuture for Paginate<P> { type Output = crate::Result<P>; type IntoFuture = BoxFuture<'static, crate::Result<P>>; }
```
Reads the page from the current request's ?page= unless .page() is given. CursorPaginator's version is .cursor(impl IntoCursor) and .cursor_name() (cursor.rs:360-377).
- **Paginator<T>** @ laravel-rust-database-0.1.2/src/pagination/mod.rs:42-350
```
pub struct Paginator<T>; pub fn new(items: Vec<T>, total: u64, per_page: u64, current_page: u64) -> Self; items(&self) -> &[T]; into_items(self) -> Vec<T>; pub fn map<U>(self, map: impl FnMut(T) -> U) -> Paginator<U>; current_page(); last_page(); per_page(); total(); with_query_string(self) -> Self; appends(self, impl Serialize) -> Self; with_path(self, impl Into<String>) -> Self; on_each_side(self, u64) -> Self
```
impl<T: Serialize> Serialize gives {current_page, data, first_page_url, from, last_page, last_page_url, links:[{url,label,page,active}], next_page_url, path, per_page, prev_page_url, to, total} (mod.rs:549-586). Also implements inertia::ProvidesScrollMetadata. Re-exported as laravel::pagination::Paginator.
- **CursorPaginator<T>** @ laravel-rust-database-0.1.2/src/pagination/cursor.rs:34-147
```
pub struct CursorPaginator<T>; map<U>; next_cursor() -> Option<String>; previous_cursor(); with_query_string(); with_path()
```
Serializes {data, path, per_page, next_cursor, next_page_url, prev_cursor, prev_page_url} (cursor.rs:149-172).
- **db::Values** @ laravel-rust-database-0.1.2/src/db/builder/expr.rs:2038-2055
```
#[derive(Clone, Debug, Default)] pub struct Values(pub(crate) Vec<(Target, Expr)>); pub fn new() -> Self; pub fn set(mut self, column: impl AsRef<str>, value: impl IntoExpr) -> Self
```
Columns are not checked. The facade re-export `db::values!` is #[doc(hidden)] (laravel-rust-0.1.2/src/db/mod.rs:42-45), so use Values::new().set().
- **Builder<M: Model>::update_values** @ laravel-rust-database-0.1.2/src/model/update.rs:582
```
pub fn update_values(&self, values: Values) -> impl Future<Output = Result<u64>> + use<M>
```
Sets updated_at unless the values include it. No hooks and no events (models.md:1648). Empty values run no query.
- **User::update_values (generated)** @ laravel-rust-model-macros-0.1.2/src/model.rs:806-819
```
#vis fn update_values(&mut self, values: ::laravel::db::Values) -> impl Future<Output = Result<()>> + Send + '_
```
Updates this row by key, then refreshes the model.
- **Builder<M: Model>::delete** @ laravel-rust-database-0.1.2/src/model/update.rs:613
```
pub fn delete(&self) -> impl Future<Output = Result<u64>> + use<M>
```
No hooks and no events. Use model.delete() for the deleting hook and the Deleted event.
- **User::delete / destroy (generated)** @ laravel-rust-model-macros-0.1.2/src/model.rs:701-776
```
#vis fn delete(self) -> impl Future<Output = Result<()>> + Send; #vis fn destroy(keys: impl IntoIterator<Item: Borrow<Key> + IntoExpr>) -> impl Future<Output = Result<u64>> + Send
```
destroy loads each model and deletes it the same way delete does.
- **db::table + insert/insert_get_id/update/delete (model-less)** @ laravel-rust-database-0.1.2/src/db/builder.rs:54; db/builder/execute.rs:695,843,1363,1391
```
pub fn table(source: impl Into<Source>) -> Builder; impl Builder { pub fn insert<R: IntoRows>(&self, rows: R) -> impl Future<Output = Result<u64>> + use<R>; pub fn insert_get_id(&self, row: Values, column: &str) -> impl Future<Output = Result<i64>> + use<>; pub fn update(&self, values: Values) -> impl Future<Output = Result<u64>> + use<>; pub fn delete(&self) -> impl Future<Output = Result<u64>> + use<> }
```
This is the only public runtime insert. Builder<M> has no insert(Values). The table builder has no Timestamps (builder/model.rs:212-219), so set created_at/updated_at yourself. No hooks, events or hashing. insert_get_id returns i64 only.
- **UserCreate / UserUpdate builders (generated)** @ laravel-rust-model-macros-0.1.2/src/model.rs:328-358, 1135-1300
```
pub struct UserCreate(CreateBuilder<User>); fn <field>(self, value: impl FillValue<T>) -> Self; fn fill(self, input: impl Fill<User>) -> Self; fn quietly(self) -> Self; IntoFuture<Output = Result<User>>. pub struct UserUpdate<'a>(UpdateBuilder<'a, User>); fn <field>(self, value: impl UpdateValue<T>) -> Self; fn fill(..); fn quietly(..); IntoFuture<Output = Result<()>>
```
CreateBuilder and UpdateBuilder are doc(hidden), but the generated wrappers and their setters are public. Runs creating/updating hooks and Created/Updated events.
- **FillValue<PasswordHash> for String/&str/&String/Password/&Password** @ laravel-rust-database-0.1.2/src/model/write.rs:189-206
```
impl FillValue<PasswordHash> for $password { fn fill(self) -> impl Future<Output = Result<PasswordHash>> + Send + 'static }
```
Typed setters and Fill hash the plaintext with bcrypt. Danger: PasswordHash::from(&str) / From<String> (core hash/mod.rs:219-229) wraps the string as an already-computed hash, so never use it with plaintext.
- **laravel::hash::make** @ laravel-rust-core-0.1.2/src/hash/mod.rs:58
```
pub async fn make(password: impl AsRef<str>) -> crate::Result<PasswordHash>
```
Use on the untyped path. PasswordHash converts to db::Value::Text (value.rs:553 text_newtype_values!).
- **#[laravel::input(fills = Model)]** @ laravel-rust-0.1.2/src/lib.rs:202-230; laravel-rust-http-macros-0.1.2/src/input.rs:52-53
```
attribute macro: derives Deserialize + Validate; with fills also derives laravel::model::Fill + #[fills(Model)]; adds #[serde(default)] to Sometimes fields
```
Fill::__fill is #[doc(hidden)] (write.rs:47-51), so get Fill only through this derive or #[derive(Fill)].
- **Sometimes<T>** @ laravel-rust-core-0.1.2/src/validation/sometimes.rs:44-50
```
pub enum Sometimes<T> { #[default] Missing, Present(T) }
```
Fill skips Missing. Sometimes<Option<T>> with null gives Present(None), which clears the column. Path: laravel::validation::Sometimes.
- **db::Value<'a>** @ laravel-rust-database-0.1.2/src/db/neutral/value.rs:47-87
```
#[non_exhaustive] pub enum Value<'a> { Boolean(Option<bool>), SmallInteger(..), Integer(..), BigInteger(Option<i64>), UnsignedInteger(..), Real(..), Double(Option<f64>), Text(Option<Cow<'a, str>>), Binary(..), Date(..), Time(..), DateTime(..), Timestamp(Option<Timestamp>), Decimal(..), Json(Option<EncodedJson>), Uuid(..), Ulid(..), Vector(..) }
```
Has From impls for primitives, String, &str, Timestamp, and Option<T: Nullable>. `impl From<serde_json::Value> for Value` gives Value::Json (json.rs:86-90), NOT a scalar. Every T: Into<Value> is IntoExpr (expr.rs:1561). Not Serialize.
- **AnyConnection::schema / Schema::columns** @ laravel-rust-database-0.1.2/src/db/schema.rs:62; db/schema/inspect.rs:482
```
pub fn schema(&self) -> Schema<'_>; pub fn columns(self, table: impl Into<String>) -> BoxFuture<'a, Result<Vec<Column>>>
```
schema::Column (inspect.rs:28-42), #[non_exhaustive]: { pub name: String, pub type_name: String /* raw, e.g. 'character varying(255)' */, pub nullable: bool, pub default: Option<String>, pub auto_increment: bool, pub comment: Option<String> }. Also tables(), indexes(t), foreign_keys(t), has_column.
- **db::default_connection / connection / manager** @ laravel-rust-database-0.1.2/src/db.rs:786-846
```
pub fn default_connection() -> Result<AnyConnection>; pub fn connection(name: &str) -> Result<AnyConnection>; pub fn manager() -> Inject<DatabaseManager>
```
Panics outside an application context. Model queries resolve the connection implicitly, through Meta.connection or else the default.
- **laravel::abort_with** @ laravel-rust-core-0.1.2/src/error.rs:716
```
pub fn abort_with(status: impl IntoStatusCode, message: impl Into<String>) -> Error
```
Use for 422/400 from coercion errors.

## Facts
- [V] #[model] derives Clone, Debug and serde::Serialize; adding them yourself is a compile error. A hidden __connection field is #[serde(skip)]. — laravel-rust-model-macros-0.1.2/src/model.rs:190-193, 1409-1436
- [V] The host User serializes without password or remember_token, because both are #[serde(skip)]. So serde_json::to_value(&user) is safe. — ~/Workspaces/laravel-rust/src/models/user.rs:14-17
- [V] Host users table: id bigserial, name varchar, email varchar unique, email_verified_at timestamp nullable, password varchar, remember_token, created_at/updated_at. The DB is Postgres (features database-postgres). — ~/Workspaces/laravel-rust/database/migrations/0001_01_01_000000_create_users_table.rs; Cargo.toml; src/config/database.rs:10-11
- [V] User::query() returns ::laravel::db::Builder<Self>, the public Builder type. Its execution methods (get/paginate/find/count) are public inherent methods, even though the module that defines them (laravel::model::query) is doc(hidden). — model-macros model.rs:653; database model/mod.rs:17-18; model/query.rs:173-500
- [V] Expr::like on Postgres compiles to `<expr>::text ilike <pattern>`, so it is case-insensitive and works on numeric columns too. — laravel-rust-database-0.1.2/src/db/builder/compile.rs:532-541; expr.rs:795-806
- [V] serde_json::Value binds as Value::Json. Passing raw JSON scalars to eq/is_in/Values::set on Postgres will type-mismatch, so coerce to typed db::Value per column first. — laravel-rust-database-0.1.2/src/db/neutral/json.rs:86-102
- [V] Hooks and events run only for instance writes (create, update, delete, destroy). insert, upsert, update_values, and query update/delete skip both. — docs models.md:1640-1648 'Which writes run hooks and events'; model/update.rs:557-560, 596-600
- [V] Builder<M>::update_values sets updated_at automatically. db::table(..).insert does not set timestamps, because a table query has no Timestamps. — database db/builder/model.rs:212-247; model/query.rs:19-26 (model query sets timestamps); db/builder.rs:54 table()
- [V] No public API inserts a model row from a runtime column map with hooks and events. CreateBuilder::set needs a typed ColumnsOf<M>, and CreateBuilder itself is doc(hidden). — model/create.rs:107-112; facade model/mod.rs:41-53 (CreateBuilder in doc(hidden) list)
- [V] A String/&str/Password set into a PasswordHash column via a typed setter or Fill is bcrypt-hashed. PasswordHash::from(String) does not hash. — model/write.rs:189-206; core hash/mod.rs:176-229
- [V] Paginator serializes into Laravel's JSON shape, with data plus links. Page URLs are built from the current request's URL and query string. Paginate::page(n) overrides the page that the request asked for. — pagination/mod.rs:30-41, 549-586, 699-745
- [V] Direction parses case-insensitively from &str; an invalid value gives a 400 error. — db/builder/expr.rs:1912-1925
- [V] db::any of an empty list matches no rows; db::all of an empty list matches every row. — expr.rs:295-325; queries.md:328
- [V] Schema::columns returns raw DB type strings, not a portable type enum. The schema is reached through AnyConnection::schema() or AnyTransaction::schema(). — db/schema/inspect.rs:28-42, 482-534; db/schema.rs:62-84
- [V] Meta.columns has no hidden or fillable flags. Field::required is only !Option && !#[default] && !key && !timestamps. — model/mod.rs:183-198; model-macros model.rs:1048-1054
- [V] The facade's `db::values!` macro re-export is #[doc(hidden)]. Values::new().set() is the public equivalent. — laravel-rust-0.1.2/src/db/mod.rs:42-46; database db/builder.rs:770-781
- [V] Sometimes fields in #[laravel::input] get #[serde(default)], so serde_json::from_value treats a missing field as Missing and unknown keys are ignored (serde's default). — laravel-rust-0.1.2/src/lib.rs:202-230
- [U] jiff Timestamp (laravel::time::Timestamp) serializes and deserializes as RFC 3339 text through serde. — laravel-rust-core-0.1.2/Cargo.toml:135-138 enables jiff serde feature; time/mod.rs:4 re-exports jiff. The exact wire format was not read from jiff's source.

## Risks
- (high) Raw JSON values bind as jsonb on Postgres, so `col("email").eq(json)` or `Values::set("name", json)` fails at runtime with a type error. → Coerce each value through a per-column ColumnKind into a typed db::Value (i64, String, bool, Timestamp, typed None) before building the condition or Values. See coerce() in the sketch.
- (high) Writing the password through the untyped path (Values, db::table) or through PasswordHash::from stores the plaintext. → S3 writes go through the typed Fill form (UserForm.password: Sometimes<String>, which hashes). On the untyped path, call laravel::hash::make(pw).await? explicitly. Never expose password in the read whitelist; it is also #[serde(skip)].
- (medium) The untyped insert (db::table.insert_get_id) skips timestamps, hooks, events and hashing, and returns only an i64 key. → For S3 use the typed create().fill(form). For the generic engine, set created_at/updated_at with laravel::now().timestamp() and accept that hooks and events do not run (document this), or have #[halogen::resource] generate a typed Fill struct per model.
- (high) Sort, filter or search column names come from the request, which risks exposing hidden columns such as password or remember_token. → Resolve every name against the resource's static column whitelist (with sortable/filterable/searchable flags) before calling col(). Reject unknown names with abort_with(422).
- (low) Paginator links use the current request's path and query. Through a JSON or XHR endpoint, or with page passed in the body, the links point to the wrong URL. → Call .page(spec.page) on Paginate and .with_path("/admin/users").with_query_string() (or .appends(&spec)) on the Paginator.
- (medium) The Model trait is not object-safe and its required __ methods are doc(hidden), so Halogen cannot be generic over a dyn Model. → Define Halogen's own object-safe DynResource<U> that returns Pin<Box<dyn Future + Send>>, implemented per model by hand now and by a macro later. Inside the impl, use only public generated methods.
- (medium) Halogen cannot name the host's app::models::User. The hand-written UserResource must live in the host (or a spike example crate that depends on the host lib). → For the spike, put UserResource in the host app, or in examples/ inside the halogen workspace with a path dependency on the host lib `app`. Halogen exports only the trait and DTOs.
- (medium) An empty password from an edit form would be hashed and saved as the empty string. → Remove `password` when it equals "" before deserializing on update, and require it on create via validation.
- (low) The Validate derive generated by #[laravel::input] may require an authorization attribute such as #[validate(anyone)], and Halogen's runtime Rules may overlap with it. → Use #[validate(anyone)] (as in sometimes.rs:21-29). Runtime Rules validation and the policy check belong to the validation and auth areas (UNVERIFIED here).

## Corrections
- `paginate(n)` does not return a paginator directly. It returns `Paginate<Paginator<M>>`, which you `.await` (IntoFuture) and can set up first with `.page(Option<u64>)` and `.page_name(..)`.
- There is no separate `ilike`. `Expr::like`, `contains`, `starts_with` and `ends_with` compile to `::text ilike` on Postgres.
- There is no Eloquent-style fillable/hidden configuration. Hidden means `#[serde(skip)]` on the model field. Fillable means the fields of a `#[laravel::input(fills = M)]` / `#[derive(Fill)]` struct.
- The untyped Values API: `Values::new().set(col, impl IntoExpr)` is public. The facade `db::values!` re-export is #[doc(hidden)], even though the docs use it. Model queries have no `insert(Values)`; runtime inserts need the model-less `db::table(M::META.table)`, which sets no timestamps and runs no hooks.
- `conn.schema().columns(t)` returns `BoxFuture<Result<Vec<db::schema::Column>>>`. Column info is a raw DB `type_name: String`, not a typed enum.
- serde_json::Value is not a neutral scalar bind. It binds as JSON, so values must be coerced per column.
- M::META.columns[].value returns db::Value, which is not Serialize, and it includes the password hash. It cannot be used to serialize rows.

## Open
- Does laravel::Error implement From<serde_json::Error>? Not checked. If it doesn't, map serialization errors with abort_with(500, ..).
- Does the #[laravel::input] / Validate derive require a struct-level #[validate(..)] authorization attribute, and how does it interact with Halogen's runtime Rules? (Belongs to the validation area.)
- Is the policy/Gate API (authorize, before) usable from a non-handler context with a dyn resource? (Belongs to the auth area.) authorize() in the sketch is hand-rolled.
- Does Paginate's Urls::current need an active request context, i.e. what happens when list() runs outside a request, such as in a test or console? Not verified.
- Is there a public way for a generic engine to create a model row with hooks from a runtime column map? None was found. Either accept untyped inserts with no hooks or events, or have halogen-macros generate a typed Fill struct per resource.
- Does unqualified col("name") on a model query ever become ambiguous? Only with joins. The sketch qualifies with META.table to be safe.
- jiff Timestamp serde wire format, assumed RFC 3339. Not read from jiff's source.

## Sketch
// ===== crates/halogen/src/resource.rs  (package-side, no host types) =====
use std::{collections::BTreeMap, future::Future, pin::Pin};
use serde::Deserialize;

pub type BoxFut<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

#[derive(Debug, Default, Deserialize)]
pub struct QuerySpec {
    pub search: Option<String>,
    pub sort: Option<String>,          // column name, whitelisted
    pub direction: Option<String>,     // "asc" | "desc" -> laravel::db::Direction
    #[serde(default)]
    pub filters: BTreeMap<String, Filter>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", content = "value", rename_all = "snake_case")]
pub enum Filter {
    Eq(serde_json::Value),
    In(Vec<serde_json::Value>),
    Null(bool),           // true => IS NULL, false => IS NOT NULL
    Contains(String),
}

#[derive(Clone, Copy, Debug)]
pub enum Kind { Int, Text, Bool, Timestamp }

#[derive(Clone, Copy, Debug)]
pub struct ColumnDef {
    pub name: &'static str,
    pub kind: Kind,
    pub nullable: bool,
    pub sortable: bool,
    pub searchable: bool,
    pub filterable: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Ability { ViewAny, View, Create, Update, Delete }

/// Object-safe: no generics on methods, no assoc consts/types, boxed futures.
pub trait DynResource<U>: Send + Sync + 'static {
    fn slug(&self) -> &'static str;
    fn columns(&self) -> &'static [ColumnDef];
    fn authorize(&self, user: &U, ability: Ability, record: Option<&serde_json::Value>) -> bool; // policy hook (auth area)
    fn list<'a>(&'a self, spec: QuerySpec) -> BoxFut<'a, serde_json::Value>;
    fn find<'a>(&'a self, key: String) -> BoxFut<'a, serde_json::Value>;
    fn save<'a>(&'a self, key: Option<String>, input: serde_json::Value) -> BoxFut<'a, serde_json::Value>;
    fn delete<'a>(&'a self, key: String) -> BoxFut<'a, ()>;
}

/// JSON -> typed db::Value (serde_json::Value would bind as jsonb!).
pub fn coerce(c: &ColumnDef, v: &serde_json::Value) -> laravel::Result<laravel::db::Value<'static>> {
    use laravel::db::Value as V;
    use laravel::time::Timestamp;
    use serde_json::Value as J;
    let bad = || laravel::abort_with(422, format!("Invalid value for `{}`.", c.name));
    Ok(match (c.kind, v) {
        (Kind::Int, J::Null) if c.nullable => V::from(None::<i64>),
        (Kind::Text, J::Null) if c.nullable => V::from(None::<String>),
        (Kind::Bool, J::Null) if c.nullable => V::from(None::<bool>),
        (Kind::Timestamp, J::Null) if c.nullable => V::from(None::<Timestamp>),
        (Kind::Int, J::Number(n)) => V::from(n.as_i64().ok_or_else(bad)?),
        (Kind::Int, J::String(s)) => V::from(s.parse::<i64>().map_err(|_| bad())?),
        (Kind::Text, J::String(s)) => V::from(s.clone()),
        (Kind::Bool, J::Bool(b)) => V::from(*b),
        (Kind::Timestamp, J::String(s)) => V::from(s.parse::<Timestamp>().map_err(|_| bad())?),
        _ => return Err(bad()),
    })
}

pub fn column<'c>(cols: &'c [ColumnDef], name: &str) -> laravel::Result<&'c ColumnDef> {
    cols.iter().find(|c| c.name == name)
        .ok_or_else(|| laravel::abort_with(422, format!("Unknown column `{name}`.")))
}

/// Builds WHERE/ORDER for any Builder<M> from a spec, using only whitelisted columns.
pub fn apply_spec<M>(
    mut q: laravel::db::Builder<M>,
    table: &str,
    cols: &'static [ColumnDef],
    spec: &QuerySpec,
) -> laravel::Result<laravel::db::Builder<M>> {
    use laravel::db::{self, Condition, Direction, col};
    let qual = |c: &ColumnDef| col(format!("{table}.{}", c.name));
    // search: OR-group across searchable columns (ILIKE on Postgres)
    if let Some(term) = spec.search.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let terms: Vec<Condition> = cols.iter().filter(|c| c.searchable).map(|c| qual(c).contains(term)).collect();
        q = q.when(!terms.is_empty(), |q| q.filter(db::any(terms)));
    }
    // filters: each its own AND-ed, parenthesised filter()
    for (name, f) in &spec.filters {
        let c = column(cols, name)?;
        if !c.filterable { return Err(laravel::abort_with(422, format!("`{name}` is not filterable."))); }
        let cond: Condition = match f {
            Filter::Eq(v) => qual(c).eq(coerce(c, v)?),
            Filter::In(vs) => qual(c).is_in(vs.iter().map(|v| coerce(c, v)).collect::<laravel::Result<Vec<_>>>()?),
            Filter::Null(true) => qual(c).is_null(),
            Filter::Null(false) => qual(c).is_not_null(),
            Filter::Contains(s) => qual(c).contains(s),
        };
        q = q.filter(cond);
    }
    // sort: runtime column + direction
    if let Some(name) = &spec.sort {
        let c = column(cols, name)?;
        if !c.sortable { return Err(laravel::abort_with(422, format!("`{name}` is not sortable."))); }
        let dir: Direction = spec.direction.as_deref().unwrap_or("asc").parse()?; // 400 on garbage
        q = q.order_by(qual(c).order(dir));
    }
    Ok(q)
}

// ===== host side (or halogen/examples): src/admin/user_resource.rs =====
use halogen::resource::*;
use laravel::model::Model;                 // for User::META
use laravel::time::Timestamp;
use laravel::validation::Sometimes;
use crate::models::User;

#[laravel::input(fills = User)]           // derives Deserialize + Validate + Fill; Sometimes => #[serde(default)]
#[validate(anyone)]                        // authz is done by DynResource::authorize; rules by runtime Rules (other area)
pub struct UserForm {
    pub name: Sometimes<String>,
    pub email: Sometimes<String>,
    pub email_verified_at: Sometimes<Option<Timestamp>>,
    pub password: Sometimes<String>,       // FillValue<PasswordHash> for String => bcrypt hash
}

pub struct UserResource;

const USER_COLUMNS: &[ColumnDef] = &[
    ColumnDef { name: "id", kind: Kind::Int, nullable: false, sortable: true, searchable: false, filterable: true },
    ColumnDef { name: "name", kind: Kind::Text, nullable: false, sortable: true, searchable: true, filterable: true },
    ColumnDef { name: "email", kind: Kind::Text, nullable: false, sortable: true, searchable: true, filterable: true },
    ColumnDef { name: "email_verified_at", kind: Kind::Timestamp, nullable: true, sortable: true, searchable: false, filterable: true },
    ColumnDef { name: "created_at", kind: Kind::Timestamp, nullable: false, sortable: true, searchable: false, filterable: false },
    ColumnDef { name: "updated_at", kind: Kind::Timestamp, nullable: false, sortable: true, searchable: false, filterable: false },
];

fn parse_key(key: &str) -> laravel::Result<<User as Model>::Key> {
    // generic form: serde_json::from_value::<M::Key>(json) works since ModelKey: DeserializeOwned
    key.parse::<i64>().map_err(|_| laravel::abort(404))
}

/// Serialize (respects #[serde(skip)] on password/remember_token) then keep only whitelisted columns.
fn row_json(user: &User) -> serde_json::Value {
    let mut full = serde_json::to_value(user).unwrap_or_default();
    let mut out = serde_json::Map::new();
    if let Some(obj) = full.as_object_mut() {
        for c in USER_COLUMNS {
            if let Some(v) = obj.remove(c.name) { out.insert(c.name.into(), v); }
        }
    }
    serde_json::Value::Object(out)
}

impl DynResource<User> for UserResource {
    fn slug(&self) -> &'static str { "users" }
    fn columns(&self) -> &'static [ColumnDef] { USER_COLUMNS }

    fn authorize(&self, user: &User, ability: Ability, record: Option<&serde_json::Value>) -> bool {
        // spike policy: verified users may do anything except delete themselves
        let _ = record;
        user.email_verified_at.is_some()
            && !matches!((ability, record.and_then(|r| r["id"].as_i64())), (Ability::Delete, Some(id)) if id == user.id)
    }

    fn list<'a>(&'a self, spec: QuerySpec) -> BoxFut<'a, serde_json::Value> {
        Box::pin(async move {
            let per_page = spec.per_page.unwrap_or(25).clamp(1, 100);
            let q = apply_spec(User::query(), User::META.table, USER_COLUMNS, &spec)?
                .order_by(User::id.desc());                       // deterministic tie-breaker
            let page = q.paginate(per_page).page(spec.page).await?   // Paginator<User>
                .with_path("/admin/users")
                .with_query_string()
                .map(|u| row_json(&u));                           // Paginator<serde_json::Value>
            Ok(serde_json::to_value(&page).map_err(laravel::Error::from)?) // {data,total,links,...}  (Error: From<serde_json::Error> UNVERIFIED -> else map_err(|e| laravel::abort_with(500, e.to_string())))
        })
    }

    fn find<'a>(&'a self, key: String) -> BoxFut<'a, serde_json::Value> {
        Box::pin(async move { Ok(row_json(&User::find_or_fail(parse_key(&key)?).await?)) }) // 404 via ModelNotFound
    }

    fn save<'a>(&'a self, key: Option<String>, mut input: serde_json::Value) -> BoxFut<'a, serde_json::Value> {
        Box::pin(async move {
            if let Some(obj) = input.as_object_mut() {
                if obj.get("password").and_then(|p| p.as_str()) == Some("") { obj.remove("password"); }
            }
            // unknown keys (id, remember_token, ...) are ignored => mass-assignment whitelist
            let form: UserForm = serde_json::from_value(input)
                .map_err(|e| laravel::abort_with(422, e.to_string()))?;
            // TODO: runtime Rules validation + authorize(Create|Update) happen in the handler before this
            let user = match key {
                None => User::create().fill(form).await?,          // creating hook + Created event
                Some(k) => {
                    let mut user = User::find_or_fail(parse_key(&k)?).await?;
                    user.update().fill(form).await?;               // updating hook + Updated event; Missing fields untouched
                    user
                }
            };
            Ok(row_json(&user))
        })
    }

    fn delete<'a>(&'a self, key: String) -> BoxFut<'a, ()> {
        Box::pin(async move { User::find_or_fail(parse_key(&key)?).await?.delete().await }) // deleting hook + Deleted event
    }
}

// ===== Untyped alternative (for a future generic engine; NO hooks/events/hashing) =====
async fn save_untyped(key: Option<i64>, input: &serde_json::Map<String, serde_json::Value>) -> laravel::Result<User> {
    use laravel::db::{self, Values};
    let mut values = Values::new();
    for (k, v) in input {
        if k == "password" {
            let plain = v.as_str().ok_or_else(|| laravel::abort_with(422, "Invalid password."))?;
            values = values.set("password", laravel::hash::make(plain).await?); // PasswordHash -> Text
            continue;
        }
        let c = column(USER_COLUMNS, k)?;
        if matches!(c.name, "id" | "created_at" | "updated_at") { continue; }
        values = values.set(c.name, coerce(c, v)?);
    }
    match key {
        Some(id) => {
            User::query().filter(User::id.eq(id)).update_values(values).await?; // sets updated_at
            User::find_or_fail(id).await
        }
        None => {
            let now = laravel::now().timestamp();
            let values = values.set("created_at", now).set("updated_at", now); // table() sets none
            let id = db::table(User::META.table).insert_get_id(values, User::META.key.name()).await?;
            User::find_or_fail(id).await
        }
    }
}

// ===== Introspection (optional; raw type strings) =====
async fn introspect(table: &str) -> laravel::Result<Vec<laravel::db::schema::Column>> {
    laravel::db::default_connection()?.schema().columns(table).await
}
