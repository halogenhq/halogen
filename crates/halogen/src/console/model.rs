//! Reads a model's fields from its source file, so that the generator knows each column's exact
//! Rust type without a database connection.

use syn::{Attribute, Fields, GenericArgument, Item, PathArguments, Type};

/// A `#[model]` struct as its source file declares it.
#[derive(Debug)]
pub struct Model {
    pub name: String,
    pub fields: Vec<Field>,
    /// Whether the file has a `halogen::columns!(Model)` line.
    pub has_columns: bool,
}

#[derive(Debug)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    /// An `Option<_>` column, which takes null.
    pub nullable: bool,
    /// A `#[default]` column, which a create may leave out.
    pub has_default: bool,
    /// A secret, or a field kept out of the model's JSON: never shown in the panel.
    pub hidden: bool,
    /// A relationship, such as `#[belongs_to] user: BelongsTo<User>`, rather than a column.
    pub relation: Option<Relation>,
}

/// A relationship field: its attribute, such as `has_many`, the related model, such as `Post` in
/// `HasMany<Post>`, and the related model's column that holds its key, when the attribute names one.
#[derive(Debug, PartialEq, Eq)]
pub struct Relation {
    pub kind: String,
    pub related: Option<String>,
    pub foreign_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Boolean,
    Timestamp,
    Date,
    Integer,
    /// A `PasswordHash`, which a form writes as a password and never shows.
    PasswordHash,
    Other,
}

impl Model {
    /// Parses the struct named `name` out of a model file.
    pub fn parse(source: &str, name: &str) -> Result<Self, String> {
        let file = syn::parse_file(source).map_err(|error| format!("can't parse the model file: {error}"))?;
        let mut has_columns = false;
        let mut fields = None;
        for item in &file.items {
            match item {
                Item::Struct(item) if item.ident == name => {
                    let Fields::Named(named) = &item.fields else {
                        return Err(format!("`{name}` has no named fields"));
                    };
                    fields = Some(named.named.iter().filter_map(Field::parse).collect());
                }
                Item::Macro(item) if is_columns_line(&item.mac, name) => has_columns = true,
                _ => {}
            }
        }
        let fields = fields.ok_or_else(|| format!("the model file has no `struct {name}`"))?;
        Ok(Self {
            name: name.to_owned(),
            fields,
            has_columns,
        })
    }

    /// The text column that names a record, such as `name` or `title`.
    pub fn title_column(&self) -> Option<&str> {
        let text = || self.fields.iter().filter(|f| f.kind == Kind::Text && !f.hidden);
        ["name", "title", "label", "email", "slug"]
            .into_iter()
            .find_map(|name| text().find(|f| f.name == name))
            .or_else(|| text().next())
            .map(|f| f.name.as_str())
    }
}

impl Field {
    fn parse(field: &syn::Field) -> Option<Self> {
        let name = field.ident.as_ref()?.to_string();
        let (ty, nullable) = match option_inner(&field.ty) {
            Some(inner) => (inner, true),
            None => (&field.ty, false),
        };
        let ident = last_ident(ty).unwrap_or_default();
        let kind = match ident.as_str() {
            "String" => Kind::Text,
            "bool" => Kind::Boolean,
            "Timestamp" => Kind::Timestamp,
            "Date" => Kind::Date,
            "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" => Kind::Integer,
            "PasswordHash" => Kind::PasswordHash,
            _ => Kind::Other,
        };
        let is_token = name == "token" || name.ends_with("_token") || ident.ends_with("Token");
        Some(Self {
            kind,
            nullable,
            has_default: field.attrs.iter().any(|attr| attr.path().is_ident("default")),
            hidden: is_token || ident == "PasswordHash" || field.attrs.iter().any(is_serde_skip),
            relation: field.attrs.iter().find_map(|attr| relation(attr, ty)),
            name,
        })
    }
}

/// `T` in `Option<T>`.
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last()?;
    if segment.ident != "Option" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

fn last_ident(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
        _ => None,
    }
}

fn is_serde_skip(attr: &Attribute) -> bool {
    let syn::Meta::List(list) = &attr.meta else {
        return false;
    };
    list.path.is_ident("serde")
        && list
            .tokens
            .clone()
            .into_iter()
            .any(|token| matches!(token.to_string().as_str(), "skip" | "skip_serializing"))
}

/// The relationship that `attr` declares on a field of type `ty`, such as `#[has_many(foreign_key =
/// "reviewer_id")]` on `HasMany<Post>`.
fn relation(attr: &Attribute, ty: &Type) -> Option<Relation> {
    let kind = attr.path().get_ident()?.to_string();
    if !(kind.starts_with("belongs_to") || kind.starts_with("has_") || kind.starts_with("morph")) {
        return None;
    }
    let mut foreign_key = None;
    if let syn::Meta::List(_) = &attr.meta {
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("foreign_key") {
                foreign_key = Some(meta.value()?.parse::<syn::LitStr>()?.value());
            } else if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse::<syn::Expr>()?;
            }
            Ok(())
        });
    }
    let related = match ty {
        Type::Path(path) => path.path.segments.last().and_then(|segment| match &segment.arguments {
            PathArguments::AngleBracketed(args) => args.args.iter().find_map(|arg| match arg {
                GenericArgument::Type(related) => last_ident(related),
                _ => None,
            }),
            _ => None,
        }),
        _ => None,
    };
    Some(Relation {
        kind,
        related,
        foreign_key,
    })
}

/// `halogen::columns!(Post)` or `columns!(Post, Comment)`.
fn is_columns_line(mac: &syn::Macro, model: &str) -> bool {
    mac.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "columns")
        && mac.tokens.clone().into_iter().any(|token| token.to_string() == model)
}

#[cfg(test)]
mod tests {
    use super::*;

    const USER: &str = r#"
        use laravel::model::model;

        #[model]
        #[derive(Authenticatable)]
        pub struct User {
            pub id: i64,
            pub name: String,
            pub email: String,
            pub email_verified_at: Option<Timestamp>,
            #[serde(skip)]
            pub password: PasswordHash,
            #[serde(skip)]
            pub remember_token: Option<RememberToken>,
            #[default]
            pub active: bool,
            pub tags: Json<Vec<String>>,
            #[belongs_to]
            pub team: BelongsTo<Team>,
        }

        halogen::columns!(User);
    "#;

    fn field<'a>(model: &'a Model, name: &str) -> &'a Field {
        model.fields.iter().find(|f| f.name == name).unwrap()
    }

    #[test]
    fn fields_keep_their_rust_types() {
        let user = Model::parse(USER, "User").unwrap();
        assert!(user.has_columns);
        assert_eq!(field(&user, "id").kind, Kind::Integer);
        assert_eq!(field(&user, "name").kind, Kind::Text);
        let verified = field(&user, "email_verified_at");
        assert_eq!((verified.kind, verified.nullable), (Kind::Timestamp, true));
        let active = field(&user, "active");
        assert_eq!((active.kind, active.has_default), (Kind::Boolean, true));
        assert_eq!(field(&user, "tags").kind, Kind::Other);
        assert_eq!(
            field(&user, "team").relation,
            Some(Relation {
                kind: "belongs_to".into(),
                related: Some("Team".into()),
                foreign_key: None,
            })
        );
    }

    #[test]
    fn secrets_and_skipped_fields_are_hidden() {
        let user = Model::parse(USER, "User").unwrap();
        assert!(field(&user, "password").hidden);
        assert!(field(&user, "remember_token").hidden);
        assert!(!field(&user, "email").hidden);

        let source = "struct Key { api_token: String, #[serde(rename = \"x\", skip_serializing)] note: String }";
        let key = Model::parse(source, "Key").unwrap();
        assert!(field(&key, "api_token").hidden);
        assert!(field(&key, "note").hidden);
    }

    #[test]
    fn the_title_is_a_well_known_text_column() {
        let user = Model::parse(USER, "User").unwrap();
        assert_eq!(user.title_column(), Some("name"));
        let tag = Model::parse("struct Tag { id: i64, code: String, label: Option<String> }", "Tag").unwrap();
        assert_eq!(tag.title_column(), Some("label"));
        let only = Model::parse("struct Tag { id: i64, code: String }", "Tag").unwrap();
        assert_eq!(only.title_column(), Some("code"));
    }

    #[test]
    fn a_missing_columns_line_or_struct_is_reported() {
        let tag = Model::parse("struct Tag { id: i64 }\ncolumns!(Other);", "Tag").unwrap();
        assert!(!tag.has_columns);
        assert!(Model::parse("struct Other { id: i64 }", "Tag").is_err());
    }
}
