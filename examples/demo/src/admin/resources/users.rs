use halogen::form::{Form, Operation, TextInput};
use halogen::schema::{self, Version};
use halogen::table::{Constraint, DateColumn, Table, TernaryFilter, TextColumn};
use halogen::{BoxAbility, BoxFuture, BoxRecordAbility, Resource, TableQuery};
use laravel::db::{Condition, Direction, any, col};
use laravel::hash::MAX_PASSWORD_BYTES;
use laravel::validation::{DatabaseRules, Field, Message, Rule, RuleError, Rules, Sometimes, ValidationRule};
use serde_json::{Map, Value};

use crate::models::{User, UserPolicy};

/// Hand-written stand-in for what `#[halogen::resource]` will generate.
pub struct UserResource {
    form: Form<User>,
    table: Table<User>,
    view_any: BoxAbility<User>,
    create: BoxAbility<User>,
    update: BoxRecordAbility<User, User>,
    delete: BoxRecordAbility<User, User>,
}

/// Writes the fields that the form lets an operation write. The rest of the input is dropped before
/// it gets here.
#[laravel::input(fills = User)]
#[validate(anyone)]
struct UserForm {
    name: Sometimes<String>,
    email: Sometimes<String>,
    password: Sometimes<String>,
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
            form: Self::form(),
            table: Self::table(),
            view_any: BoxAbility::new(UserPolicy::view_any),
            create: BoxAbility::new(UserPolicy::create),
            update: BoxRecordAbility::new(UserPolicy::update),
            delete: BoxRecordAbility::new(UserPolicy::delete),
        }
    }

    fn form() -> Form<User> {
        Form::new().schema((
            TextInput::make(User::name)
                .required()
                .rule(Rule::string())
                .rule(Rule::max_length(255)),
            TextInput::make(User::email).email().required().rule(Rule::email()),
            TextInput::make(User::password)
                .password()
                .rule(Rule::min_length(8))
                .rule(Rule::custom(HashablePassword)),
        ))
    }

    fn table() -> Table<User> {
        Table::new()
            .columns((
                TextColumn::make(User::id).label("ID").sortable().toggleable(),
                TextColumn::make(User::name).sortable().searchable(),
                TextColumn::make(User::email).sortable().searchable().toggleable(),
                DateColumn::make(User::created_at).sortable().toggleable(),
            ))
            .filters([TernaryFilter::make(User::email_verified_at)
                .name("verified")
                .label("Email verified")])
    }

    /// The form's rules for the fields `operation` shows, plus the checks that depend on the
    /// operation: a new user needs a password, and the email must be unique among the other users.
    fn rules(&self, operation: Operation, id: Option<i64>) -> Rules {
        let rules = match operation {
            Operation::Create => Rules::new().field("password", [Rule::required()]),
            Operation::Edit => Rules::new(),
        };
        self.form
            .fields()
            .filter(|field| !field.is_hidden_on(operation))
            .fold(rules, |rules, field| rules.field(field.name(), field.rules()))
            .field("email", [Rule::unique_in::<String>("users", "email").ignore(id)])
    }

    /// Keeps only what `operation` writes, and validates it. A blank password is dropped first, so
    /// that it keeps the current one on edit.
    async fn input(
        &self,
        operation: Operation,
        id: Option<i64>,
        input: Map<String, Value>,
    ) -> laravel::Result<UserForm> {
        let input = self.form.dehydrate(operation, input);
        self.rules(operation, id).validate(&input).await?;
        Ok(serde_json::from_value(Value::Object(input))?)
    }
}

fn parse_key(key: &str) -> laravel::Result<i64> {
    key.parse().map_err(|_| laravel::abort(404))
}

fn to_json(value: impl serde::Serialize) -> laravel::Result<Value> {
    Ok(serde_json::to_value(value)?)
}

fn column(name: &str) -> laravel::db::Expr {
    col(format!("users.{name}"))
}

fn condition(constraint: Constraint) -> Option<Condition> {
    Some(match constraint {
        Constraint::IsNull(name) => column(name).is_null(),
        Constraint::IsNotNull(name) => column(name).is_not_null(),
        Constraint::Equals(name, Value::Bool(value)) => column(name).eq(value),
        Constraint::Equals(name, Value::String(value)) => column(name).eq(value),
        Constraint::Equals(..) => return None,
    })
}

impl Resource<User> for UserResource {
    fn slug(&self) -> &'static str {
        "users"
    }

    fn schema(&self) -> schema::Resource {
        schema::Resource {
            v: Version,
            slug: "users".into(),
            model_label: "user".into(),
            plural_model_label: "users".into(),
            navigation_label: "Users".into(),
            navigation_icon: Some("users".into()),
            record_route_key_name: "id".into(),
            record_title_attribute: Some("name".into()),
            form: self.form.to_schema(),
            table: self.table.to_schema(),
        }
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
                let searchable = self.table.searchable_columns();
                builder = builder.filter(any(searchable.into_iter().map(|name| column(name).contains(term))));
            }
            for condition in self.table.constraints(&query.filters).into_iter().filter_map(condition) {
                builder = builder.filter(condition);
            }
            let sortable = self.table.sortable_columns();
            let sort = query.sort.as_deref().filter(|s| sortable.contains(s)).unwrap_or("id");
            let direction = if query.descending {
                Direction::Desc
            } else {
                Direction::Asc
            };
            let page = builder
                .order_by(column(sort).order(direction))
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
            let form = self.input(Operation::Create, None, input).await?;
            to_json(User::create().fill(form).await?)
        })
    }

    fn update<'a>(&'a self, user: &'a User, key: &'a str, input: Map<String, Value>) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let mut record = User::find_or_fail(parse_key(key)?).await?;
            self.update.check(user, &record).await?.authorize()?;
            let form = self.input(Operation::Edit, Some(record.id), input).await?;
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
