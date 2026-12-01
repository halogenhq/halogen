use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, Ident, ItemFn, Path};

/// The columns that `form()` binds its fields to: the `title` of each `TextInput::make(Post::title)`
/// or `Select::relationship(Post::user_id, ..)`, in order and without repeats. Layouts are searched
/// too, since they hold their fields in the same expression.
pub fn form_columns(model: &Path, form: &syn::ImplItemFn) -> Vec<Ident> {
    let model = &model.segments.last().expect("a path has a segment").ident;
    let mut finder = Finder {
        model,
        columns: Vec::new(),
    };
    finder.visit_block(&form.block);
    finder.columns
}

struct Finder<'a> {
    model: &'a Ident,
    columns: Vec<Ident>,
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let (Expr::Path(function), Some(Expr::Path(argument))) = (&*call.func, call.args.first()) {
            let constructor = function.path.segments.last().map(|segment| &segment.ident);
            let segments: Vec<_> = argument.path.segments.iter().map(|segment| &segment.ident).collect();
            if constructor.is_some_and(|name| name == "make" || name == "relationship")
                && let [.., model, column] = segments[..]
                && model == self.model
                && !self.columns.contains(column)
            {
                self.columns.push(column.clone());
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}
