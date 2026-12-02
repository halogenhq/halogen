use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, Ident, ItemFn, Path};

/// What `form()` or `table()` binds its components to, read from the calls that take a column of
/// the model first, such as `TextInput::new(Post::title)` or
/// `Select::relationship(Post::user_id, User::name)`. Layouts are searched too, since they hold
/// their fields in the same expression.
pub struct BoundColumns {
    /// The columns, in order and without repeats.
    pub columns: Vec<Ident>,
    /// The relationships, one per foreign key column.
    pub relationships: Vec<Relationship>,
}

/// A `relationship(Post::user_id, User::name)` call.
pub struct Relationship {
    /// The foreign key column: `user_id`.
    pub key: Ident,
    /// The related model: `User`.
    pub related: Path,
    /// The related model's column that labels its records: `name`.
    pub title: Ident,
}

pub fn bound_columns(model: &Path, form: &syn::ImplItemFn) -> BoundColumns {
    let model = &model.segments.last().expect("a path has a segment").ident;
    let mut finder = Finder {
        model,
        found: BoundColumns {
            columns: Vec::new(),
            relationships: Vec::new(),
        },
    };
    finder.visit_block(&form.block);
    finder.found
}

struct Finder<'a> {
    model: &'a Ident,
    found: BoundColumns,
}

impl Finder<'_> {
    /// The column that `argument` names, when it is a column of the model, as in `Post::title`.
    fn column<'e>(&self, argument: Option<&'e Expr>) -> Option<&'e Ident> {
        let Some(Expr::Path(argument)) = argument else {
            return None;
        };
        match argument.path.segments.iter().collect::<Vec<_>>()[..] {
            [.., model, column] if model.ident == *self.model => Some(&column.ident),
            _ => None,
        }
    }
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(column) = self.column(call.args.first()) {
            if !self.found.columns.contains(column) {
                self.found.columns.push(column.clone());
            }
            let is_relationship = matches!(
                &*call.func,
                Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "relationship")
            );
            if is_relationship
                && let Some(Expr::Path(title)) = call.args.iter().nth(1)
                && title.path.segments.len() > 1
                && !self
                    .found
                    .relationships
                    .iter()
                    .any(|relationship| relationship.key == *column)
            {
                let mut related = title.path.clone();
                let title = related
                    .segments
                    .pop()
                    .expect("the path has segments")
                    .into_value()
                    .ident;
                related.segments.pop_punct();
                self.found.relationships.push(Relationship {
                    key: column.clone(),
                    related,
                    title,
                });
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}
