use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprLit, ExprMethodCall, Ident, ItemFn, Lit, LitStr, Path};

/// What `form()` or `table()` binds its components to, read from the calls that take a column of
/// the model first, such as `TextInput::new(Post::title)` or
/// `Select::relationship(Post::user_id, User::name)`. Layouts are searched too, since they hold
/// their fields in the same expression.
pub struct BoundColumns {
    /// The columns, in order and without repeats.
    pub columns: Vec<Ident>,
    /// The relationships, one per foreign key column.
    pub relationships: Vec<Relationship>,
    /// The names of the `Placeholder::new("created_at")` calls. A placeholder binds no column, but
    /// shows the record's attribute of its name.
    pub placeholders: Vec<LitStr>,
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
    let mut finder = Finder::new(model);
    finder.visit_block(&form.block);
    finder.found
}

/// The columns that `table()` passes to `columns(..)`, in order and without repeats: those the list
/// page shows. A filter binds a column too, but the page receives no value of it.
pub fn shown_columns(model: &Path, table: &syn::ImplItemFn) -> Vec<Ident> {
    let mut shown = Shown {
        model,
        columns: Vec::new(),
    };
    shown.visit_block(&table.block);
    shown.columns
}

struct Finder<'a> {
    model: &'a Ident,
    found: BoundColumns,
}

impl<'a> Finder<'a> {
    fn new(model: &'a Path) -> Self {
        Self {
            model: &model.segments.last().expect("a path has a segment").ident,
            found: BoundColumns {
                columns: Vec::new(),
                relationships: Vec::new(),
                placeholders: Vec::new(),
            },
        }
    }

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

/// The name of a `Placeholder::new("created_at")` call.
fn placeholder(call: &ExprCall) -> Option<&LitStr> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let [.., component, constructor] = function.path.segments.iter().collect::<Vec<_>>()[..] else {
        return None;
    };
    if component.ident != "Placeholder" || constructor.ident != "new" {
        return None;
    }
    match call.args.first() {
        Some(Expr::Lit(ExprLit {
            lit: Lit::Str(name), ..
        })) => Some(name),
        _ => None,
    }
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(name) = placeholder(call)
            && !self.found.placeholders.contains(name)
        {
            self.found.placeholders.push(name.clone());
        }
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

struct Shown<'a> {
    model: &'a Path,
    columns: Vec<Ident>,
}

impl<'ast> Visit<'ast> for Shown<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "columns" {
            let mut finder = Finder::new(self.model);
            for argument in &call.args {
                finder.visit_expr(argument);
            }
            for column in finder.found.columns {
                if !self.columns.contains(&column) {
                    self.columns.push(column);
                }
            }
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}
