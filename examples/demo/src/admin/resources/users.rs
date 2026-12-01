use halogen::{BoxAbility, BoxFuture, BoxRecordAbility, Resource, TableQuery};
use laravel::db::{Direction, any, col};
use laravel::hash::MAX_PASSWORD_BYTES;
use laravel::validation::{DatabaseRules, Field, Message, Rule, RuleError, Rules, Sometimes, ValidationRule};
use serde_json::{Map, Value, json};

use crate::models::{User, UserPolicy};

const SEARCHABLE: &[&str] = &["name", "email"];
const SORTABLE: &[&str] = &["id", "name", "email", "created_at"];

/// Hand-written stand-in for what `#[halogen::resource]` will generate.
pub struct UserResource {
    view_any: BoxAbility<User>,
    create: BoxAbility<User>,
    update: BoxRecordAbility<User, User>,
    delete: BoxRecordAbility<User, User>,
}

#[laravel::input(fills = User)]
#[validate(anyone)]
struct UserForm {
    name: Sometimes<String>,
    email: Sometimes<String>,
    password: Sometimes<String>,
}

/// The edit form hides `password`, so an update must not write it.
#[laravel::input(fills = User)]
#[validate(anyone)]
struct UserEditForm {
    name: Sometimes<String>,
    email: Sometimes<String>,
}

/// bcrypt can't hash a longer password, and `hash::make` would fail with a 422 that has no field error.
struct HashablePassword;

impl ValidationRule for HashablePassword {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(password) if password.len() > MAX_PASSWORD_BYTES => Err(field.reject(
                Message::new("The :attribute field must not be greater than :max bytes.")
                    .with("max", MAX_PASSWORD_BYTES.to_string()),
            )),
            _ => Ok(()),
        }
    }
}

impl UserResource {
    pub fn new() -> Self {
        Self {
            view_any: BoxAbility::new(UserPolicy::view_any),
            create: BoxAbility::new(UserPolicy::create),
            update: BoxRecordAbility::new(UserPolicy::update),
            delete: BoxRecordAbility::new(UserPolicy::delete),
        }
    }

    fn rules(id: Option<i64>) -> Rules {
        let rules = Rules::new()
            .field("name", [Rule::required(), Rule::string(), Rule::max_length(255)])
            .field(
                "email",
                (
                    Rule::required(),
                    Rule::email(),
                    Rule::unique_in::<String>("users", "email").ignore(id),
                ),
            );
        match id {
            None => rules.field(
                "password",
                [Rule::required(), Rule::min_length(8), Rule::custom(HashablePassword)],
            ),
            Some(_) => rules.sometimes("name").sometimes("email"),
        }
    }
}

fn parse_key(key: &str) -> laravel::Result<i64> {
    key.parse().map_err(|_| laravel::abort(404))
}

fn to_json(value: impl serde::Serialize) -> laravel::Result<Value> {
    Ok(serde_json::to_value(value)?)
}

impl Resource<User> for UserResource {
    fn slug(&self) -> &'static str {
        "users"
    }

    fn schema(&self) -> Value {
        json!({
            "slug": "users",
            "modelLabel": "user",
            "pluralModelLabel": "users",
            "navigationLabel": "Users",
            "navigationIcon": "users",
            "recordKey": "id",
            "recordTitleAttribute": "name",
            "columns": [
                { "name": "id", "label": "ID", "sortable": true, "searchable": false, "toggleable": true },
                { "name": "name", "label": "Name", "sortable": true, "searchable": true, "toggleable": false },
                { "name": "email", "label": "Email", "sortable": true, "searchable": true, "toggleable": true },
                { "name": "created_at", "label": "Created at", "sortable": true, "searchable": false, "toggleable": true, "type": "datetime" },
            ],
            "fields": [
                { "name": "name", "label": "Name", "type": "text", "required": true },
                { "name": "email", "label": "Email", "type": "email", "required": true },
                { "name": "password", "label": "Password", "type": "password", "required": true, "hiddenOn": "edit" },
            ],
            "filters": [{ "name": "verified", "label": "Email verified", "type": "ternary" }],
        })
    }

    fn can_view_any<'a>(&'a self, user: &'a User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(self.view_any.check(user).await?.allowed()) })
    }

    fn can_create<'a>(&'a self, user: &'a User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(self.create.check(user).await?.allowed()) })
    }

    fn index<'a>(&'a self, user: &'a User, query: TableQuery) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            self.view_any.check(user).await?.authorize()?;
            let mut builder = User::query();
            if let Some(term) = &query.search {
                builder = builder.filter(any(SEARCHABLE.iter().map(|c| col(format!("users.{c}")).contains(term))));
            }
            match query.filters.get("verified").map(String::as_str) {
                Some("1") => builder = builder.filter(col("users.email_verified_at").is_not_null()),
                Some("0") => builder = builder.filter(col("users.email_verified_at").is_null()),
                _ => {}
            }
            let sort = query.sort.as_deref().filter(|s| SORTABLE.contains(s)).unwrap_or("id");
            let direction = if query.descending {
                Direction::Desc
            } else {
                Direction::Asc
            };
            let page = builder
                .order_by(col(format!("users.{sort}")).order(direction))
                .paginate(query.per_page.unwrap_or(15).min(100))
                .page(query.page)
                .await?;
            to_json(page)
        })
    }

    fn show<'a>(&'a self, user: &'a User, key: &'a str) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let record = User::find_or_fail(parse_key(key)?).await?;
            self.update.check(user, &record).await?.authorize()?;
            to_json(record)
        })
    }

    fn store<'a>(&'a self, user: &'a User, input: Map<String, Value>) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            self.create.check(user).await?.authorize()?;
            Self::rules(None).validate(&input).await?;
            let form: UserForm = serde_json::from_value(Value::Object(input))?;
            to_json(User::create().fill(form).await?)
        })
    }

    fn update<'a>(&'a self, user: &'a User, key: &'a str, input: Map<String, Value>) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let mut record = User::find_or_fail(parse_key(key)?).await?;
            self.update.check(user, &record).await?.authorize()?;
            Self::rules(Some(record.id)).validate(&input).await?;
            let form: UserEditForm = serde_json::from_value(Value::Object(input))?;
            record.update().fill(form).await?;
            to_json(record)
        })
    }

    fn destroy<'a>(&'a self, user: &'a User, key: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let record = User::find_or_fail(parse_key(key)?).await?;
            self.delete.check(user, &record).await?.authorize()?;
            record.delete().await
        })
    }
}
