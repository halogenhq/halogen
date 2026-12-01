# validation + authorization + auth user (S3 policy/validation core, CSRF for S1/S2 bundle)

Everything S3 needs is public API in laravel-rust 0.1.2, with a few constraints. All paths below are relative to ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f; "http" means laravel-rust-http-0.1.2/src and "lr" means laravel-rust-0.1.2/src.

VALIDATION: Runtime validation is `laravel::validation::Rules`, run with `async fn validate(&self, input: &serde_json::Map<String, Value>) -> Result<(), ValidationError>`. There is no request parameter, so rules that read the request fail with a 500: `current_password`, `Unique::ignore_user`, `ignore_route`, and route filters. Use `Unique::ignore(id)` for updates. Database rules (`unique_in`, `exists_in`) also need the app context, which handlers already have.
- `ValidationError` is `Invalid(InvalidInput) | Failed(laravel::Error)` and converts into `laravel::Error` with `?`.
- The built-in renderer decides the response. A JSON request gets 422 `{message, errors:{field:[msgs]}}`. A browser or Inertia request with a session gets `Redirect::back()` with errors flashed under `errors.<form>` plus old input. Inertia's Session impl merges these into its error bags and sends the first message per field.
- `Rules` is not Clone, so build it fresh in a function. `Rule` is Clone.
- There are NO `boolean`, `integer`, `numeric` or `array` constructors. Use `min_value`/`max_value`/`between` (they reject non-numbers), `unique_in::<i64>` (decodes as T), `Rule::list()`, or `Rule::custom`.
- `nullable` and `sometimes` are `Rules` methods, not `Rule`s.
- Rules cannot be inspected or serialized in 0.1.2. PR laravel/rust-framework#369 ("Let packages read validation rules and the route table") is OPEN and not merged, so Halogen must keep its own field metadata for the client.
- Messages are English only. PR rust-framework#309 (JSON translations) is an OPEN DRAFT.
- Issue laravel/rust#94 is OPEN: the skill's docs-path.sh points at a docs/ directory that is not in the published crate. Use the web docs. (rust-framework#94 is an unrelated closed PR.)
- Typed validation (`#[laravel::input]`, `Valid<T>`, `ValidatesRequest`) cannot model dynamic fields: the derive does not support `#[serde(flatten)]`, and implementing `Validate` by hand needs the doc-hidden `__private::Project`. Runtime `Rules` is the right path for DynResource.

AUTHORIZATION: Policies are `#[policy] impl XPolicy { pub fn update(user: &User, rec: &R) -> bool | Access | laravel::Result<_> }`. Methods may be async and may take `Option<&User>` to allow guests. The optional `before(user [, ability: &str]) -> Option<bool>` is injected into every method by the macro, so it still runs when Halogen calls the fn pointer directly. The ability string `before` receives is the Rust fn name, e.g. `view_any`.
- Checks go through `Authorizable::can/authorize(ability, args)` (every Authenticatable gets it), `Auth<U>::can/authorize`, or `Request::can/authorize::<U>`. All are generic over `impl Ability<U, Args, M>`, so they are not object-safe. `Ability::check(self, Option<&U>, Args)` is public, so Halogen can erase a policy fn into a boxed closure keyed by an enum or string. Nothing maps ability names to functions for you.
- There is NO Gate (no `define`/`allows`) in 0.1.2. Only policy fns exist.
- 403: `Access::authorize()` returns `abort_with(403, msg)`; `Access::deny_as_not_found()` gives 404. You can also use `laravel::abort(403)`, `abort_with` or `abort!`.

AUTH USER: The extractors are `Auth<U>` (guests allowed; `.user()`, `.check()`, `.can()`, `.authorize()`, `.attempt()`, `.logout()`) and `Authenticated<U>(pub U)`. `request.user::<U>()` also works. U must be the session guard's type (host: `auth.session::<model::Users<User>>()`), so Halogen is generic `Halogen<U>` and the host picks User.
- Guests hitting `Authenticated` or `Authenticate` are sent to the app's single `#[auth::page(login)]` page, or get a 401 if there is none or the request is JSON. Halogen should NOT mark its own login page; pages are app-wide singletons found via inventory. It needs its own guard middleware that redirects to /admin/login.

CSRF: `PreventRequestForgery` lets GET/HEAD/OPTIONS through. It also passes `Sec-Fetch-Site: same-origin`, or a token in `_token` > `X-CSRF-TOKEN` (raw session token) > `X-XSRF-TOKEN` (the encrypted `XSRF-TOKEN` cookie, which it sets non-HttpOnly on every response). A mismatch returns 419. It needs StartSession before it. The Inertia v3.8 XhrHttpClient (router, useForm, `http`, `useHttp`) and axios send X-XSRF-TOKEN from the cookie automatically. Raw `fetch` must read the cookie, decodeURIComponent it, and send X-XSRF-TOKEN, or send X-CSRF-TOKEN from a meta tag.

## APIs
- **Rules::new** @ laravel-rust-http-0.1.2/src/validation/mod.rs:1099
```
pub fn new() -> Self
```
Rules is #[derive(Debug, Default)] (mod.rs:1041), NOT Clone. Re-exported as laravel::validation::Rules (lr/validation/mod.rs:9-13).
- **Rules::field** @ laravel-rust-http-0.1.2/src/validation/mod.rs:1107
```
pub fn field<M>(mut self, name: impl Into<String>, rules: impl IntoRules<M>) -> Self
```
Takes an array, Vec or iterator of R: Into<Rule>, or a tuple (up to 12) mixing Rule, Unique and Exists (mod.rs:1066-1094). It appends to the field's existing rules.
- **Rules::nullable / sometimes / label / invalid / alias / each_value / nested / each** @ laravel-rust-http-0.1.2/src/validation/mod.rs:1135,1144,1186,1194,1202,1301
```
pub fn nullable(mut self, name: impl Into<String>) -> Self; pub fn sometimes(mut self, name: impl Into<String>) -> Self; pub fn label(mut self, name: impl Into<String>, label: impl Into<String>) -> Self; pub fn invalid(mut self, name: impl Into<String>, message: impl Into<String>) -> Self; pub fn each_value<M>(mut self, name: impl Into<String>, rules: impl IntoRules<M>) -> Self
```
`sometimes` is for PATCH-style partial updates: when the field is missing, none of its rules run, including required.
- **Rules::validate** @ laravel-rust-http-0.1.2/src/validation/mod.rs:1362
```
pub async fn validate(&self, input: &Map<String, Value>) -> Result<(), ValidationError>
```
Map is serde_json::Map (mod.rs:14). There is no request, so request-reading rules return ValidationError::Failed with a 500 (mod.rs:1357-1360, 851-858). DB rules need the app context (tests/validation_database.rs:510-513 use app.scope).
- **ValidationError** @ laravel-rust-http-0.1.2/src/validation/validation_error.rs:40-66
```
pub enum ValidationError { Invalid(InvalidInput), Failed(crate::Error) }  impl From<ValidationError> for crate::Error
```

- **InvalidInput** @ laravel-rust-http-0.1.2/src/validation/invalid_input.rs:45-120
```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Status)] #[serde(transparent)] #[status(422)] pub struct InvalidInput { errors: IndexMap<String, Vec<String>>, form: Option<String> }; pub fn new() -> Self; pub fn with(mut self, field: impl Into<String>, message: impl Into<String>) -> Self; pub fn add(&mut self, field: impl Into<String>, message: impl Into<String>) -> &mut Self; pub const fn errors(&self) -> &IndexMap<String, Vec<String>>; pub fn for_form(mut self, form: impl Into<String>) -> Self
```
Serializes as {field:[msgs]}. Display is the first message plus ' (and N more errors)' (:136-153).
- **invalid_input::render (internal renderer)** @ laravel-rust-http-0.1.2/src/validation/invalid_input.rs:159-178
```
pub(crate) fn render(error: &Error, request: &Request, status: StatusCode) -> Option<Response>
```
If expects_json: (status, Json({message, errors})). Otherwise, if the status is 422 and there is a session: Redirect::back().with_errors(invalid).with_input_map(&form_input). Internal, but this is what happens when a handler returns the error with ?.
- **Request::expects_json** @ laravel-rust-http-0.1.2/src/routing/request.rs:13-28
```
pub fn expects_json(&self) -> bool
```
True for an api-group route, wants_json (Accept JSON), or (ajax && no x-inertia header && accepts anything). An Inertia visit therefore gets a redirect back, and useHttp/fetch with Accept: application/json gets a 422 JSON body.
- **Redirect::with_errors** @ laravel-rust-http-0.1.2/src/validation/responses.rs:20
```
pub fn with_errors(mut self, errors: impl Borrow<InvalidInput>) -> Self
```
Flashes {form: errors}. The Inertia Session impl merges flashed 'errors' into Inertia's error bags (http/inertia/mod.rs:993-1023). The client gets the first message per field (inertia-laravel-rust-0.1.1/src/errors.rs:76) and the X-Inertia-Error-Bag header (header.rs:30).
- **Rule constructors (selection)** @ laravel-rust-http-0.1.2/src/validation/rules.rs:277-1345
```
pub const fn required() -> Self; pub const fn string() -> Self; pub const fn max_length(max: usize) -> Self; pub const fn min_length(min: usize) -> Self; pub const fn email() -> Self; pub const fn date() -> Self; pub const fn datetime() -> Self; pub fn one_of(values: impl IntoIterator<Item = impl Into<String>>) -> Self; pub fn min_value(min: impl Into<Number>) -> Self; pub fn max_value(max: impl Into<Number>) -> Self; pub fn between(min: impl Into<Number>, max: impl Into<Number>) -> Self; pub const fn accepted() -> Self; pub const fn list() -> Self; pub const fn password() -> Self; pub const fn confirmed() -> Self; pub fn regex(pattern: impl AsRef<str>) -> Result<Self, regex::Error>; pub fn date_format(formats: impl IntoIterator<Item = impl Into<String>>) -> Result<Self, jiff::Error>; pub fn required_if(field: impl Into<String>, value: impl Into<RuleValue>) -> Self; pub fn message(mut self, message: impl Into<String>) -> Self; pub const fn bail() -> Self
```
Full list at rules.rs:247-1345. There is no boolean/integer/numeric/nullable Rule: the Kind enum at rules.rs:120-246 has no such variants. Rule::__database (rules.rs:971), __string_type, __password and __implied_by_type are #[doc(hidden)].
- **Rule::custom / ValidationRule** @ laravel-rust-http-0.1.2/src/validation/rules.rs:1345; mod.rs:896-912
```
pub fn custom(rule: impl ValidationRule + 'static) -> Self;  pub trait ValidationRule: Send + Sync { fn validate(&self, field: &Field<'_>) -> impl Future<Output = Result<(), RuleError>> + Send; fn implicit(&self) -> bool { false } }
```
Async rules are allowed and may call resolve(). Field has pub name, pub value: Option<&InputValue>, pub input: &InputObject (mod.rs:651-660). Field::reject(&self, message: impl Into<Message>) -> RuleError (mod.rs:731). RuleError { Invalid(String), Failed(crate::Error) } (rule_error.rs).
- **DatabaseRules::unique_in / exists_in (trait impl on Rule)** @ laravel-rust-0.1.2/src/validation/database.rs:474-618
```
fn unique_in<T>(table: impl Into<String>, column: impl Into<String>) -> Unique where T: DeserializeOwned + Into<db::Value<'static>>;  fn exists_in<T>(table: impl Into<String>, column: impl Into<String>) -> Exists where T: DeserializeOwned + Into<db::Value<'static>>;  fn unique<M, C>(column: crate::model::Column<M, C>) -> Unique
```
`use laravel::validation::DatabaseRules;` is needed (requires the 'database' feature; lr/validation/mod.rs:19-21). Both use the default connection. T also type-checks the value ('must be an integer').
- **Unique::ignore / ignore_column / ignore_user / ignore_route / filter** @ laravel-rust-0.1.2/src/validation/database.rs:142-200
```
pub fn ignore<'a>(mut self, id: impl Into<db::Value<'a>>) -> Self; pub fn ignore_column(mut self, column: impl Into<String>) -> Self; pub fn ignore_user(mut self) -> Self; pub fn ignore_route<P: Model + RouteModel>(mut self, parameter: impl Into<String>) -> Self
```
impl From<Unique> for Rule (database.rs:656). With Rules::validate only ignore(id) works; ignore_user and ignore_route need a request (database.rs:243-248). ignore(None::<i64>) skips nothing.
- **ValidatesRequest (typed path)** @ laravel-rust-http-0.1.2/src/validation/mod.rs:624-646
```
pub trait ValidatesRequest: Validate { fn authorize(request: &Request) -> impl Future<Output = crate::Result<bool>> + Send; fn rules(&self, request: &Request, rules: Rules) -> impl Future<Output = crate::Result<Rules>> + Send { .. } }
```
Used by Valid<T>, ValidRequest<T> and Request::validate::<T>() (request.rs:83). Validate requires the doc-hidden decoded::Project (mod.rs:290; re-exported via #[doc(hidden)] __private, mod.rs:106-121).
- **Request::parse / Request::json / laravel::http::Json** @ laravel-rust-http-0.1.2/src/validation/request.rs:33,174,364; http/json.rs:34,56
```
pub fn parse<T: FromInput>(&self) -> Result<T>;  pub fn json<T: FromInput>(&self) -> Result<T>;  pub struct Json<T>(pub T)  impl<S: Send + Sync, T: FromInput> FromRequest<S> for Json<T>; impl<T: Serialize> IntoResponse for Json<T>
```
serde_json::Map<String, Value> implements FromInput, because it is DeserializeOwned and implements Project (decoded.rs:1303). The Request extractor loads the input (http/request.rs:795-802). Json requires Content-Type: application/json, otherwise 415.
- **#[policy] attribute** @ laravel-rust-http-macros-0.1.2/src/lib.rs:88; expansion in policy.rs:12-71,162-192; re-exported as laravel::auth::policy (http/auth/mod.rs:120)
```
#[proc_macro_attribute] pub fn policy(args: TokenStream, input: TokenStream) -> TokenStream
```
Goes on an inherent impl, not generic. Every fn except `before` is an ability. `before(user[, ability:&str]) -> Option<bool>` is inlined into each ability, so direct calls also run it. The ability name is the Rust ident (e.g. view_any). There is no generated name-to-fn table.
- **Access** @ laravel-rust-http-0.1.2/src/auth/policy.rs:30-94
```
pub struct Access(Option<Denial>); pub fn allow() -> Self; pub fn deny(message: impl Into<String>) -> Self; pub fn deny_with_status(status: impl IntoStatusCode) -> Self; pub fn deny_as_not_found() -> Self; pub fn allowed(&self) -> bool; pub fn authorize(self) -> Result<()>; impl From<bool> for Access
```
Not Serialize. authorize() returns abort_with(403, msg) or abort(status).
- **Decision** @ laravel-rust-http-0.1.2/src/auth/policy.rs:98-140
```
pub trait Decision: Send { fn into_access(self) -> Result<Access>; #[doc(hidden)] fn __before(allowed: bool) -> Self; }
```
Implemented for bool, Access, and Result<T: Decision>.
- **Ability** @ laravel-rust-http-0.1.2/src/auth/policy.rs:155-158
```
pub trait Ability<U, Args, M>: Copy + Send + Sync { fn check(self, user: Option<&U>, args: Args) -> impl Future<Output = Result<Access>> + Send; }
```
Blanket impls for fn(&U, ..0-3 args) and fn(Option<&U>, ..) returning a Decision, sync or async (policy.rs:160-262). Args are () / A / (A,B) / (A,B,C). The marker types Sync0..GuestAsync3 are #[doc(hidden)] but inferred. `check` is public, so it can be type-erased.
- **Authorizable::can / authorize** @ laravel-rust-http-0.1.2/src/auth/policy.rs:316-339; blanket impl<U: Authenticatable> Authorizable for U (policy.rs:342)
```
fn can<Args: Send, M>(&self, ability: impl Ability<Self, Args, M>, args: Args) -> impl Future<Output = Result<bool>> + Send;  fn authorize<Args: Send, M>(&self, ability: impl Ability<Self, Args, M>, args: Args) -> impl Future<Output = Result<()>> + Send
```
Usage: user.can(PostPolicy::update, &post).await?. Generic methods, so not object-safe.
- **Auth<U>** @ laravel-rust-http-0.1.2/src/auth/guard.rs:178,244,377-430,510,528
```
pub struct Auth<U: Authenticatable>(Arc<State<U>>); impl FromRequestParts<S> for Auth<U> (Rejection = Error); pub async fn user(&self) -> Result<Option<U>>; pub async fn id(&self) -> Result<Option<U::Id>>; pub async fn check(&self) -> Result<bool>; pub async fn can<Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<bool>; pub async fn authorize<Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<()>; pub fn attempt<'a>(&'a self, login: &'a str, password: &'a Password) -> PendingAttempt<'a, U>; pub async fn logout(&self) -> Result<()>
```
Auth::of(parts) is #[doc(hidden)] (guard.rs:308). It needs a Session extension or a RequestGuard user, otherwise a 500 (guard.rs:338-356). attempt failure is a 422 on U::LOGIN_FIELD. PendingAttempt: IntoFuture<Output = Result<U>>, plus .remember(bool).
- **Authenticated<U>** @ laravel-rust-http-0.1.2/src/auth/guard.rs:283-303
```
#[derive(Debug, Clone)] pub struct Authenticated<U>(pub U); impl Deref<Target = U>; impl<U: Authenticatable, S> FromRequestParts<S> for Authenticated<U>
```
A guest is rejected with unauthenticated(), which redirects to the app-wide #[auth::page(login)] or returns a 401 (middleware.rs:52-80).
- **Request::user / authenticated / can / authorize** @ laravel-rust-http-0.1.2/src/auth/request.rs:26,46,68,84
```
pub async fn user<U: Authenticatable>(&self) -> Result<Option<U>>; pub async fn authenticated(&self) -> Result<bool>; pub async fn can<U: Authenticatable, Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<bool>; pub async fn authorize<U: Authenticatable, Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<()>
```

- **Authenticatable** @ laravel-rust-http-0.1.2/src/auth/mod.rs:257-278
```
pub trait Authenticatable: Clone + Send + Sync + 'static { type Id: Serialize + DeserializeOwned + PartialEq + Send + Sync + 'static; const LOGIN_FIELD: &'static str = "email"; fn auth_id(&self) -> Self::Id; fn auth_password(&self) -> Option<&PasswordHash>; fn remember_token(&self) -> Option<&str>; }
```

- **Authenticate middleware** @ laravel-rust-http-0.1.2/src/auth/middleware.rs:29-41
```
#[derive(Debug, Clone, Copy, Default)] pub struct Authenticate; impl Middleware for Authenticate
```
Redirects to the single app login page. Halogen should write its own middleware that redirects to /admin/login.
- **abort / abort_with / abort!** @ laravel-rust-core-0.1.2/src/error.rs:655,694,716; re-exported at lr/lib.rs:148
```
pub fn abort(status: impl IntoStatusCode) -> Error; pub fn abort_with(status: impl IntoStatusCode, message: impl Into<String>) -> Error; macro_rules! abort
```
OrAbort<T> for Option<T>: fn or_abort(self, status: impl IntoStatusCode) -> Result<T> (core error.rs:875-888).
- **PreventRequestForgery** @ laravel-rust-http-0.1.2/src/session/forgery.rs:45-88,136-170; path laravel::http::middleware::PreventRequestForgery
```
#[derive(Debug, Clone, Default)] pub struct PreventRequestForgery { .. } pub fn new() -> Self; pub fn except<I, S>(mut self, paths: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>; pub const fn origin_only(mut self) -> Self; pub const fn allow_same_site(mut self) -> Self
```
Token order: _token > X-CSRF-TOKEN > X-XSRF-TOKEN (the decrypted XSRF-TOKEN cookie). Sets the XSRF-TOKEN cookie (http_only(false), session cookie config) on every response. Mismatch is 419. A missing session is a 500.

## Facts
- [V] Rules::validate takes &serde_json::Map<String, Value> and has no request; request-reading rules fail with ValidationError::Failed (500). — http/validation/mod.rs:14 (use serde_json::{Map, Value}), :1342-1362 doc and signature, :851-858 Field::request error text
- [V] There are no Rule::boolean, Rule::integer, Rule::numeric or Rule::nullable constructors in 0.1.2. — Kind enum http/validation/rules.rs:120-246 and the constructor list rules.rs:247-1370; nullable is Rules::nullable (mod.rs:1186)
- [V] Rules is not Clone (only Debug, Default); Rule is Clone. — http/validation/mod.rs:1041 #[derive(Debug, Default)] pub struct Rules; rules.rs:39 #[derive(Clone, Debug)] pub struct Rule
- [V] Unique::ignore(id) works without a request; ignore_user and ignore_route need the request. — lr/validation/database.rs:142-176, 243-248 (field.request("unique")?)
- [V] Returning ValidationError/InvalidInput via ? gives 422 JSON for JSON clients and Redirect::back with flashed errors and old input for session browsers, including Inertia visits. — http/validation/invalid_input.rs:159-178; routing/request.rs:13-28 (x-inertia excluded from expects_json); validation/responses.rs:20-30
- [V] Flashed validation errors reach Inertia's errors prop (first message per field, error bags supported) when the route runs the Inertia middleware. — http/inertia/mod.rs:993-1023 (Session::pull merges 'errors'); inertia-laravel-rust-0.1.1/src/errors.rs:22,76,124; header.rs:30
- [U] The future of Rules::validate is Send. — Inferred: Request::validate returns `impl Future + Send` (request.rs:83-85) and awaits the same validate_decoded; ErasedRule returns a Send BoxFuture (rules.rs:1802-1811). Not compiler-checked for Rules::validate itself.
- [V] There is no Gate API in laravel-rust 0.1.2; authorization is only policy fns plus Authorizable/Auth/Request can/authorize and ValidatesRequest::authorize. — rg for Gate/define/allows finds no auth gate; laravel::auth exports at lr/auth/mod.rs:61-65 list Ability, Access, Authorizable, Decision, policy and no Gate; authorization.md has no Gate section
- [V] #[policy] injects before() into each ability body, so calling PostPolicy::update directly (or via a stored fn pointer) still runs before; the ability name passed to before is the Rust ident (snake_case). — http-macros/src/policy.rs:162-192; docs authorization.md:563 ('before runs in a direct call too')
- [U] Ability::check is a public trait method, so a policy fn can be erased into Arc<dyn Fn(Option<&U>, &R) -> BoxFuture<Result<Access>>>. — http/auth/policy.rs:155-158. The HRTB bound `F: for<'a> Ability<U, &'a R, Mk>` is not compiler-checked.
- [V] Only one app-wide login page exists; Authenticated<U>/Authenticate redirect guests there (or 401 for JSON or no login page). — http/auth/pages.rs (Pages.login: Option<Page>, collected via inventory); middleware.rs:52-80
- [V] Auth<U> requires U to be the registered session guard's user type and a Session extension on the route. — http/auth/guard.rs:329-356 (no_session_guard error; 'this route has no request guard and no session' error)
- [V] Host app registers auth.session::<model::Users<User>>(); User has no admin/role field; secrets are #[serde(skip)]. — ~/Workspaces/laravel-rust/src/app.rs:12-14; src/models/user.rs:6-18
- [V] CSRF: XSRF-TOKEN cookie (encrypted, non-HttpOnly) is set on every response through PreventRequestForgery; X-XSRF-TOKEN header is decrypted and checked; X-CSRF-TOKEN takes the raw token; Sec-Fetch-Site same-origin bypasses the token check; mismatch → 419. — http/session/forgery.rs:14-35,90-131,136-170,177-183; docs csrf.md:35-74
- [V] The Inertia v3.8 client sends X-XSRF-TOKEN from the XSRF-TOKEN cookie and X-Requested-With automatically; @inertiajs/core exports `http`, and @inertiajs/react exports useHttp. — ~/Workspaces/laravel-rust/node_modules/@inertiajs/core/dist/index.js:2101-2175 (XhrHttpClient), :5417 exports; @inertiajs/react/dist/index.js:1786,2185; core package.json version 3.8.0
- [V] PR laravel/rust-framework#369 'Let packages read validation rules and the route table' is OPEN, not merged, not draft (updated 2026-11-30). It would add Rules::fields, FieldRules, Rule::name, Rule::parameters, ValidationRule::name, a public validation::Schema, RouteInfo::group and routing::routes(). — gh api repos/laravel/rust-framework/pulls/369 (laravel/rust/pulls/369 → 404)
- [V] PR laravel/rust-framework#309 '[Prototype] JSON translations' is an OPEN DRAFT (updated 2026-11-25). Validation messages would be translated through JSON keys, and packages would register app.translations(embed!("lang")). — gh api repos/laravel/rust-framework/pulls/309
- [V] Issue laravel/rust#94 'docs-path.sh points to a docs/ directory that isn't in the published laravel-rust crate' is OPEN. laravel/rust-framework#94 is a different, closed PR (Dates helpers). — gh api repos/laravel/rust/issues/94; gh api repos/laravel/rust-framework/issues/94
- [V] serde_json::Map<String, Value> can be read from a request with request.parse() (form or JSON) or laravel::http::Json<Map<..>> (JSON only), and the Request extractor pre-loads input. — http/validation/decoded.rs:1303 (Project for Map); validation/mod.rs:560-562 (FromInput blanket); validation/request.rs:174,364-378; http/request.rs:795-802
- [V] The runtime Rules API is documented only in rustdoc, not in the validation.md web guide. — grep 'Rules::' in https://laravel.com/rust/docs/0.x/validation.md finds only ValidatesRequest::rules usage (lines 443-560)

## Risks
- (medium) Runtime validation has no request context, so there is no ignore_user, ignore_route or current_password, and errors are not tied to a typed form. → Use Unique::ignore(record_id) explicitly. Run current-password checks by hand with Auth::check_password. Set the form name via InvalidInput::for_form if needed (match ValidationError::Invalid and re-wrap).
- (low) Missing boolean/integer/numeric rules; checkbox/toggle fields need custom rules. → Ship halogen::rules::{Boolean, Integer} as ValidationRule impls via Rule::custom; use unique_in::<i64>, min_value or max_value for numbers.
- (medium) Rules are not inspectable or serializable (PR #369 is open), so the React form cannot derive required/max from Rules. → Halogen's Field builder is the source of truth. It emits both the Rules and a JSON field schema. Adopt Rules::fields if #369 merges.
- (medium) Generic policy APIs (impl Ability<U,Args,M>) are not object-safe; the HRTB erasure `for<'a> Ability<U, &'a R, Mk>` is not compiler-verified, especially for async policy fns (Future1 with for<'u>). → Compile the erasure helper in the spike for a sync fn and an async fn first. Fallback: a typed ResourcePolicy<U,R> trait with explicit methods that call user.can(XPolicy::update, rec).
- (high) Using Authenticated<U>/Authenticate in /admin redirects guests to the HOST login page, and marking a Halogen handler #[auth::page(login)] would collide with the host's (pages are app-wide singletons). → Halogen's own middleware checks request.authenticated()/Auth<U>::user(). For a guest it redirects to /admin/login (non-JSON) or returns abort(401) (JSON). Handlers use Auth<U> plus an explicit check.
- (high) Auth<U> fails with a 500 if the admin route group lacks StartSession (Session extension) or U differs from the host's session guard type. → The admin group must include StartSession and PreventRequestForgery, same as the web group (S1 area). Halogen<U> is generic and the host passes its User type.
- (medium) Raw fetch() from the embedded bundle does not send the CSRF token, so it gets a 419 over plain HTTP and in old browsers. → Use Inertia router/useForm/useHttp or @inertiajs/core `http` (automatic X-XSRF-TOKEN). Otherwise read the XSRF-TOKEN cookie and send X-XSRF-TOKEN, or render csrf_token() into a meta tag for X-CSRF-TOKEN.
- (low) Validation messages are English-only (PR #309 is a draft). → Use Rule::message and Rules::label/invalid for custom text; revisit when localization lands.
- (low) before() receives the snake_case Rust ident (view_any), not the camelCase frontend ability names. → Keep a ResourceAbility enum with an explicit camelCase↔fn mapping. Name policy fns view_any/view/create/update/delete.

## Corrections
- PRs #369 and #309 are in laravel/rust-framework, not laravel/rust (`gh api repos/laravel/rust/pulls/369` returns 404). #369 is open and not merged; #309 is an open draft.
- Issue #94: laravel/rust#94 is an open docs-path.sh issue. laravel/rust-framework#94 is an unrelated closed PR.
- The task's `Rules::new().field(name, [Rule::...]).validate(&map)` is correct, but validate is async: `.validate(&map).await`. The map is `serde_json::Map<String, Value>`, not a HashMap.
- Rule::boolean, Rule::integer, Rule::numeric and Rule::nullable do not exist. Nullability is `Rules::nullable(name)`.
- `unique_in` is not an inherent Rule method. It comes from the `laravel::validation::DatabaseRules` trait (needs the database feature), takes a type parameter (`Rule::unique_in::<String>("users","email")`), and returns `Unique` (convert with .into() inside a Rule array).
- There is no Gate in laravel-rust 0.1.2. Authorization is only policies (#[policy]) plus can/authorize on Authorizable, Auth<U> and Request.
- `user.can(PostPolicy::update, &post)` is `Authorizable::can<Args: Send, M>(&self, ability: impl Ability<Self, Args, M>, args: Args) -> impl Future<Output = Result<bool>> + Send`. It is generic and therefore not object-safe.
- Web docs have no section for runtime Rules::validate; rustdoc is the only source.

## Open
- Does `F: for<'a> Ability<U, &'a R, Mk>` compile for fn items, and for async policy fns via Future1's for<'u> bound? This must be checked in the spike. Fallback: a typed trait that calls user.can(XPolicy::f, rec).
- Is the Rules::validate future Send in practice? It should be, by analogy with Request::validate being + Send, but it needs a compile-time assert_send check in the spike.
- Does the `#[laravel::middleware]` fn signature and `Redirect::to` argument type match the require_admin_user sketch? That belongs to the routing/middleware area and was not verified here.
- What is the exact @inertiajs/core `http.request` config shape (headers/data keys), and does useHttp set Accept: application/json? Only XSRF/X-Requested-With handling was verified (core dist index.js:2160-2175).
- Does `Rule::one_of(["true","false"])` match JSON booleans by their text representation? The doc says 'text representation' but this was not tested, so a custom Boolean rule is recommended instead.
- Should old-input flashing for redirect-back exclude password fields with runtime Rules? Rules::validate does not call hide_passwords (only Request::validate does), so the password may be flashed back as old input. Needs verification; mitigate by removing password before returning, or by always using JSON for admin CRUD.
- PR #369 (rule introspection) is still open. Should Halogen design its Field schema so it can later switch to Rules::fields?

## Sketch
// ===================== halogen/src/auth/ability.rs =====================
// Erase typed policy fns into object-safe checks. Verified APIs: laravel::auth::{Ability, Access, Authenticatable}.
use std::sync::Arc;
use futures_util::future::BoxFuture;
use laravel::auth::{Ability, Access, Authenticatable};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResourceAbility { ViewAny, View, Create, Update, Delete }

impl ResourceAbility {
    pub const ALL: [Self; 5] = [Self::ViewAny, Self::View, Self::Create, Self::Update, Self::Delete];
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "viewAny" | "view_any" => Self::ViewAny,
            "view" => Self::View,
            "create" => Self::Create,
            "update" => Self::Update,
            "delete" => Self::Delete,
            _ => return None,
        })
    }
    pub const fn needs_record(self) -> bool { matches!(self, Self::View | Self::Update | Self::Delete) }
}

pub type ClassCheck<U> =
    Arc<dyn for<'a> Fn(Option<&'a U>) -> BoxFuture<'a, laravel::Result<Access>> + Send + Sync>;
pub type RecordCheck<U, R> =
    Arc<dyn for<'a> Fn(Option<&'a U>, &'a R) -> BoxFuture<'a, laravel::Result<Access>> + Send + Sync>;

/// e.g. class_check(UserPolicy::view_any) for `fn view_any(user: &User) -> bool`
pub fn class_check<U, F, Mk>(f: F) -> ClassCheck<U>
where U: Sync + Send + 'static, F: Ability<U, (), Mk> + 'static, Mk: 'static {
    Arc::new(move |user| Box::pin(f.check(user, ())))
}

/// e.g. record_check(UserPolicy::update) for `fn update(user: &User, rec: &User) -> Access`
/// UNVERIFIED that the HRTB bound is satisfied by fn items (especially async fns); compile this first.
pub fn record_check<U, R, F, Mk>(f: F) -> RecordCheck<U, R>
where U: Sync + Send + 'static, R: Sync + Send + 'static,
      F: for<'a> Ability<U, &'a R, Mk> + 'static, Mk: 'static {
    Arc::new(move |user, rec| Box::pin(f.check(user, rec)))
}

/// Missing ability = deny (fail closed).
pub struct PolicyMap<U, R> {
    pub view_any: Option<ClassCheck<U>>,
    pub create: Option<ClassCheck<U>>,
    pub view: Option<RecordCheck<U, R>>,
    pub update: Option<RecordCheck<U, R>>,
    pub delete: Option<RecordCheck<U, R>>,
}

impl<U: Authenticatable, R: Send + Sync + 'static> PolicyMap<U, R> {
    pub async fn check(&self, user: Option<&U>, ability: ResourceAbility, rec: Option<&R>) -> laravel::Result<Access> {
        use ResourceAbility::*;
        match (ability, rec) {
            (ViewAny, _) => run_class(&self.view_any, user).await,
            (Create, _) => run_class(&self.create, user).await,
            (View, Some(r)) => run_rec(&self.view, user, r).await,
            (Update, Some(r)) => run_rec(&self.update, user, r).await,
            (Delete, Some(r)) => run_rec(&self.delete, user, r).await,
            (_, None) => Ok(Access::deny_as_not_found()),
        }
    }
    /// For UI flags (Access is not Serialize, so use .allowed()).
    pub async fn flags(&self, user: Option<&U>, rec: Option<&R>) -> laravel::Result<serde_json::Map<String, serde_json::Value>> {
        let mut m = serde_json::Map::new();
        for a in ResourceAbility::ALL {
            if a.needs_record() && rec.is_none() { continue; }
            let key = serde_json::to_value(a)?.as_str().unwrap_or_default().to_owned();
            m.insert(key, self.check(user, a, rec).await?.allowed().into());
        }
        Ok(m)
    }
}
async fn run_class<U>(c: &Option<ClassCheck<U>>, u: Option<&U>) -> laravel::Result<Access> {
    match c { Some(c) => c(u).await, None => Ok(Access::from(false)) }
}
async fn run_rec<U, R>(c: &Option<RecordCheck<U, R>>, u: Option<&U>, r: &R) -> laravel::Result<Access> {
    match c { Some(c) => c(u, r).await, None => Ok(Access::from(false)) }
}

// ===================== halogen/src/validation/rules.rs =====================
use laravel::validation::{Field, Rule, RuleError, ValidationRule, InputValue};

/// Missing `boolean` rule. Accepts true/false, 0/1, "0"/"1", "true"/"false", "on"/"off".
pub struct Boolean;
impl ValidationRule for Boolean {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let ok = match field.value {
            Some(InputValue::Bool(_)) => true,
            Some(InputValue::Number(n)) => n.as_i64().is_some_and(|n| n == 0 || n == 1),
            Some(InputValue::String(s)) => matches!(s.as_str(), "0" | "1" | "true" | "false" | "on" | "off"),
            _ => false,
        };
        if ok { Ok(()) } else { Err(field.reject("The :attribute field must be true or false.")) }
    }
}
pub fn boolean() -> Rule { Rule::custom(Boolean) }

// ===================== host app: src/models/user.rs (policy beside model) =====================
use laravel::auth::{Access, policy};
pub struct UserPolicy;
#[policy]
impl UserPolicy {
    // optional: fn before(user: &User, ability: &str) -> Option<bool> { .. }  // ability = "view_any" etc.
    pub fn view_any(_user: &User) -> bool { true }
    pub fn view(_user: &User, _rec: &User) -> bool { true }
    pub fn create(_user: &User) -> bool { true }
    pub fn update(_user: &User, _rec: &User) -> bool { true }
    pub fn delete(user: &User, rec: &User) -> Access {
        if user.id == rec.id { Access::deny("You cannot delete yourself.") } else { Access::allow() }
    }
}

// ===================== halogen spike: DynResource<U> (object-safe) =====================
use futures_util::future::BoxFuture;
use laravel::auth::Authenticatable;
use laravel::validation::{DatabaseRules, Rule, Rules};
use serde_json::{Map, Value};

#[derive(Clone, Copy)] pub enum Op { Create, Update }

pub trait DynResource<U: Authenticatable>: Send + Sync + 'static {
    fn slug(&self) -> &'static str;
    /// Fresh each call: Rules is not Clone.
    fn rules(&self, op: Op, id: Option<i64>) -> Rules;
    fn index<'a>(&'a self, user: Option<&'a U>, q: &'a ListQuery) -> BoxFuture<'a, laravel::Result<Value>>;
    fn store<'a>(&'a self, user: Option<&'a U>, input: Map<String, Value>) -> BoxFuture<'a, laravel::Result<Value>>;
    fn update<'a>(&'a self, user: Option<&'a U>, id: i64, input: Map<String, Value>) -> BoxFuture<'a, laravel::Result<Value>>;
    fn destroy<'a>(&'a self, user: Option<&'a U>, id: i64) -> BoxFuture<'a, laravel::Result<()>>;
}
pub struct ListQuery { pub search: Option<String>, pub sort: Option<String>, pub desc: bool,
                       pub filters: Map<String, Value>, pub page: u32, pub per_page: u32 }

pub struct UserResource { pub policy: PolicyMap<User, User> }

impl UserResource {
    pub fn new() -> Self {
        Self { policy: PolicyMap {
            view_any: Some(class_check(UserPolicy::view_any)),
            create: Some(class_check(UserPolicy::create)),
            view: Some(record_check(UserPolicy::view)),
            update: Some(record_check(UserPolicy::update)),
            delete: Some(record_check(UserPolicy::delete)),
        } }
    }
    async fn find(&self, _id: i64) -> laravel::Result<Option<User>> { todo!("DB area: model query API") }
}

impl DynResource<User> for UserResource {
    fn slug(&self) -> &'static str { "users" }

    fn rules(&self, op: Op, id: Option<i64>) -> Rules {
        let mut r = Rules::new()
            .field("name", [Rule::required(), Rule::string(), Rule::max_length(255)])
            .field("email", [
                Rule::required(), Rule::string(), Rule::email(), Rule::max_length(255),
                Rule::unique_in::<String>("users", "email").ignore(id).into(), // Unique -> Rule
            ])
            .nullable("email_verified_at")
            .field("email_verified_at", [Rule::datetime()])
            .label("email_verified_at", "verified at");
        r = match op {
            Op::Create => r.field("password", [Rule::required(), Rule::password()]),
            Op::Update => r.sometimes("password").field("password", [Rule::required(), Rule::password()]),
        };
        r
    }

    fn index<'a>(&'a self, user: Option<&'a User>, _q: &'a ListQuery) -> BoxFuture<'a, laravel::Result<Value>> {
        Box::pin(async move {
            self.policy.check(user, ResourceAbility::ViewAny, None).await?.authorize()?; // 403
            todo!("DB area: search/filter/sort/paginate")
        })
    }

    fn store<'a>(&'a self, user: Option<&'a User>, input: Map<String, Value>) -> BoxFuture<'a, laravel::Result<Value>> {
        Box::pin(async move {
            self.policy.check(user, ResourceAbility::Create, None).await?.authorize()?;   // authorize BEFORE validate
            self.rules(Op::Create, None).validate(&input).await?;                         // 422 JSON / redirect-back
            todo!("DB area: insert only rule-declared keys; hash password")
        })
    }

    fn update<'a>(&'a self, user: Option<&'a User>, id: i64, input: Map<String, Value>) -> BoxFuture<'a, laravel::Result<Value>> {
        Box::pin(async move {
            let rec = self.find(id).await?;
            self.policy.check(user, ResourceAbility::Update, rec.as_ref()).await?.authorize()?; // None -> 404
            self.rules(Op::Update, Some(id)).validate(&input).await?;
            todo!("DB area: update")
        })
    }

    fn destroy<'a>(&'a self, user: Option<&'a User>, id: i64) -> BoxFuture<'a, laravel::Result<()>> {
        Box::pin(async move {
            let rec = self.find(id).await?;
            self.policy.check(user, ResourceAbility::Delete, rec.as_ref()).await?.authorize()?;
            todo!("DB area: delete")
        })
    }
}

// ===================== halogen handlers (generic over host user U) =====================
use laravel::auth::Auth;
use laravel::http::{Json, Request};
use laravel::OrAbort;

pub async fn update_handler<U: Authenticatable>(auth: Auth<U>, request: Request) -> laravel::Result<Json<Value>> {
    let user = auth.user().await?;                       // Option<U>; guard middleware already rejected guests
    let slug = request.route("resource").or_abort(404)?;
    let id: i64 = request.route("id").and_then(|s| s.parse().ok()).or_abort(404)?;
    let res: std::sync::Arc<dyn DynResource<U>> = halogen_registry::<U>().get(slug).or_abort(404)?; // S1 area: registry via container
    let input: Map<String, Value> = request.parse()?;   // form or JSON body
    Ok(Json(res.update(user.as_ref(), id, input).await?))
}

/// Admin guard (do NOT use Authenticate/Authenticated: they redirect to the HOST login page).
/// UNVERIFIED: exact #[laravel::middleware] fn shape; see the routing/middleware area.
pub async fn require_admin_user(request: Request, next: laravel::http::Next) -> laravel::Result<laravel::http::Response> {
    if request.authenticated().await? { return Ok(next.run(request).await); }
    if request.expects_json() { return Err(laravel::abort(401)); }
    Ok(laravel::http::IntoResponse::into_response(laravel::http::Redirect::to("/admin/login")))  // UNVERIFIED Redirect::to arg type
}

// Admin login (verified: Auth::attempt; failure = 422 on U::LOGIN_FIELD with redirect-back)
// let user = auth.attempt(&email, &password).remember(remember).await?;   // password: laravel::hash::Password

// ===================== React bundle (TS) =====================
// 1) Inertia visits: router.post/put/delete and useForm send X-XSRF-TOKEN from the XSRF-TOKEN cookie automatically.
//    Server returns redirect-back; errors arrive as page.props.errors (first message per field).
import { useForm } from '@inertiajs/react'
const form = useForm({ name: '', email: '', password: '' })
form.put(`/admin/resources/users/${id}`)              // form.errors.email -> "The email has already been taken."

// 2) JSON CRUD (S3) with Inertia v3's http client (XSRF handled):
import { http } from '@inertiajs/core'                // also: useHttp from '@inertiajs/react'
// UNVERIFIED: exact http.request config shape; it is XhrHttpClient.request(config) with {method,url,data,headers}
await http.request({ method: 'put', url: `/admin/api/users/${id}`, data: payload,
                     headers: { Accept: 'application/json' } })   // 422 -> {message, errors:{field:[...]}}; 403 -> {message}

// 3) Raw fetch fallback:
function xsrf(): string | null {
  const m = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]*)/)
  return m ? decodeURIComponent(m[1]) : null
}
await fetch(`/admin/api/users/${id}`, {
  method: 'PUT', credentials: 'same-origin',
  headers: { 'Content-Type': 'application/json', Accept: 'application/json',
             'X-Requested-With': 'XMLHttpRequest', ...(xsrf() ? { 'X-XSRF-TOKEN': xsrf()! } : {}) },
  body: JSON.stringify(payload),
})  // 419 = CSRF mismatch, 422 = validation, 403 = policy, 401 = guest
