// The generated items declare parameters of their own, such as `T` or `U`, so each of the host's is called by its
// declared name prefixed with `Halogen` (`HalogenU`).

use std::collections::{BTreeSet, HashMap};

use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::visit_mut::{self, VisitMut};
use syn::{
    AngleBracketedGenericArguments, ExprPath, GenericArgument, GenericParam, Generics, Ident, Item, ItemImpl,
    PathArguments, Type, TypePath, WherePredicate,
};

use super::Declaration;

/// The parameters of a generic declaration: the host's user first, and for a resource the parameters after it, such
/// as the model that a plugin's resource takes from the application.
pub(crate) struct Parameters {
    pub(crate) generics: Generics,
    // Each parameter's declared and internal names, the user's first.
    params: Vec<(Ident, Ident)>,
    forwarded: Generics,
}

impl Parameters {
    /// The block's parameters: the user alone, or with `more` the user and the parameters after it.
    pub(crate) fn of(block: &ItemImpl, ident: &Ident, attribute: &str, more: bool) -> syn::Result<Option<Self>> {
        let generics = &block.generics;
        let arguments = self_arguments(&block.self_ty);
        if generics.params.is_empty() && generics.where_clause.is_none() && arguments.is_none() {
            return Ok(None);
        }
        let usage = if more {
            format!(
                "`{attribute}` takes the host's user as its first generic parameter, and any other after it, which \
                 its type takes in their order: `impl<U: TagsUser, T: TagModel> {ident}<U, T>`"
            )
        } else {
            format!(
                "`{attribute}` takes one generic parameter, the host's user, which its type takes: \
                 `impl<U: AnnouncementsUser> {ident}<U>`"
            )
        };
        let declared: Vec<&Ident> = generics
            .params
            .iter()
            .map(|param| match param {
                GenericParam::Type(param) => Some(&param.ident),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .filter(|declared| !declared.is_empty() && (more || declared.len() == 1))
            .ok_or_else(|| syn::Error::new_spanned(generics, &usage))?;
        let takes_them = arguments.is_some_and(|arguments| {
            arguments.args.len() == declared.len()
                && arguments.args.iter().zip(&declared).all(|(argument, declared)| {
                    matches!(
                        argument,
                        GenericArgument::Type(Type::Path(path)) if path.qself.is_none() && path.path.is_ident(*declared)
                    )
                })
        });
        if !takes_them {
            return Err(syn::Error::new_spanned(&block.self_ty, usage));
        }
        let params: Vec<(Ident, Ident)> = declared
            .into_iter()
            .map(|declared| {
                let internal = format_ident!("Halogen{}", declared, span = declared.span());
                (declared.clone(), internal)
            })
            .collect();
        let mut forwarded = generics.clone();
        for (declared, internal) in &params {
            Rename {
                from: declared,
                to: internal,
            }
            .visit_generics_mut(&mut forwarded);
        }
        Ok(Some(Self {
            generics: generics.clone(),
            params,
            forwarded,
        }))
    }

    /// The user's parameter as the block declares it.
    pub(crate) fn declared_user(&self) -> &Ident {
        &self.params[0].0
    }

    /// The user's parameter as the generated items name it.
    pub(crate) fn user(&self) -> syn::Path {
        self.params[0].1.clone().into()
    }

    /// The internal names of the parameters after the user's.
    pub(crate) fn others(&self) -> impl Iterator<Item = &Ident> {
        self.params[1..].iter().map(|(_, internal)| internal)
    }

    /// Whether `path` is one of the parameters after the user's, by its internal name.
    pub(crate) fn is_other(&self, path: &syn::Path) -> bool {
        self.others().any(|internal| path.is_ident(internal))
    }

    /// `tokens` with the parameters after the user's called by their internal names, as the generated items call
    /// them, so that what reads the block's arguments and hooks matches what the items name.
    pub(crate) fn internal_names(&self, tokens: TokenStream) -> TokenStream {
        self.params[1..].iter().fold(tokens, |tokens, (declared, internal)| {
            rename_tokens(tokens, declared, internal)
        })
    }

    /// Makes each of `items` that names the parameters, by their internal names, generic over those it names,
    /// directly or through the items that it names, and names those items with them. `own` are the declaration's own
    /// types, which take every parameter.
    pub(crate) fn forward(&self, own: &[&Ident], items: TokenStream) -> syn::Result<TokenStream> {
        let mut file: syn::File = syn::parse2(items)?;
        let every: BTreeSet<usize> = (0..self.params.len()).collect();
        let mut takes: HashMap<Ident, BTreeSet<usize>> =
            own.iter().map(|ident| ((*ident).clone(), every.clone())).collect();
        let mut needs: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); file.items.len()];
        loop {
            let mut grew = false;
            for (item, needs) in file.items.iter().zip(&mut needs) {
                let tokens = item.to_token_stream();
                let name = item_name(item);
                let mut named: BTreeSet<usize> = self
                    .params
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, internal))| names(tokens.clone(), internal))
                    .map(|(at, _)| at)
                    .collect();
                for (ident, taken) in &takes {
                    if names(tokens.clone(), ident) {
                        named.extend(taken);
                    }
                }
                if named.len() > needs.len() {
                    *needs = named;
                    grew = true;
                }
                let Some(name) = name.filter(|_| !needs.is_empty()) else {
                    continue;
                };
                let taken = takes.entry(name.clone()).or_default();
                if taken.len() < needs.len() {
                    taken.extend(needs.iter());
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        let (functions, structs) = Self::explicit(&file, &needs);
        let internal: Vec<&Ident> = self.params.iter().map(|(_, internal)| internal).collect();
        let takes: HashMap<Ident, Vec<&Ident>> = takes
            .into_iter()
            .map(|(ident, taken)| (ident, taken.iter().map(|at| internal[*at]).collect()))
            .collect();
        for (item, needs) in file.items.iter_mut().zip(&needs) {
            let mut rewrite = Rewrite {
                takes: &takes,
                functions: &functions,
                structs: &structs,
                own,
            };
            visit_mut::visit_item_mut(&mut rewrite, item);
            if !needs.is_empty() {
                self.declare(item, needs);
            }
        }
        Ok(file.items.into_iter().map(|item| item.into_token_stream()).collect())
    }

    // The functions and the structs that take parameters, with the number of type parameters of their own, which a
    // call or a literal leaves to inference before naming those it takes: a call's arguments may be as generic as a
    // downcast, which names no model.
    fn explicit(file: &syn::File, needs: &[BTreeSet<usize>]) -> (HashMap<Ident, usize>, HashMap<Ident, usize>) {
        let (mut functions, mut structs) = (HashMap::new(), HashMap::new());
        for (item, needs) in file.items.iter().zip(needs) {
            let (generics, ident, taken) = match item {
                Item::Fn(function) => (&function.sig.generics, &function.sig.ident, &mut functions),
                Item::Struct(declared) => (&declared.generics, &declared.ident, &mut structs),
                _ => continue,
            };
            if !needs.is_empty() && generics.const_params().next().is_none() {
                taken.insert(ident.clone(), generics.type_params().count());
            }
        }
        (functions, structs)
    }

    // Declares the parameters at `needs` on `item`, with the bounds and the predicates that name them alone. A type
    // alias takes them without bounds, which it wouldn't enforce.
    fn declare(&self, item: &mut Item, needs: &BTreeSet<usize>) {
        let (generics, bounded) = match item {
            Item::Fn(function) => (&mut function.sig.generics, true),
            Item::Impl(implementation) => (&mut implementation.generics, true),
            Item::Struct(declared) => (&mut declared.generics, true),
            Item::Enum(declared) => (&mut declared.generics, true),
            Item::Trait(declared) => (&mut declared.generics, true),
            Item::Type(declared) => (&mut declared.generics, false),
            _ => return,
        };
        let taken: Vec<&Ident> = needs.iter().map(|at| &self.params[*at].1).collect();
        generics.params.extend(
            self.forwarded
                .params
                .iter()
                .filter(|param| matches!(param, GenericParam::Type(param) if taken.contains(&&param.ident)))
                .map(|param| match (param, bounded) {
                    (GenericParam::Type(param), false) => {
                        let ident = &param.ident;
                        syn::parse_quote!(#ident)
                    }
                    _ => param.clone(),
                }),
        );
        let Some(clause) = self.forwarded.where_clause.as_ref().filter(|_| bounded) else {
            return;
        };
        let untaken: Vec<&Ident> = self
            .params
            .iter()
            .map(|(_, internal)| internal)
            .filter(|internal| !taken.contains(internal))
            .collect();
        let predicates: Vec<&WherePredicate> = clause
            .predicates
            .iter()
            .filter(|predicate| {
                let tokens = predicate.to_token_stream();
                !untaken.iter().any(|internal| names(tokens.clone(), internal))
            })
            .collect();
        if !predicates.is_empty() {
            generics
                .make_where_clause()
                .predicates
                .extend(predicates.into_iter().cloned());
        }
    }

    /// `error` with the parameters called by their declared names, as the block calls them. A message that names
    /// one points at the start of what it pointed at, since only its first token's place can be read back.
    pub(crate) fn declared_error(&self, error: syn::Error) -> syn::Error {
        let mut errors = error.into_iter().map(|error| {
            let message = error.to_string();
            let declared = self.params[1..]
                .iter()
                .fold(message.clone(), |message, (declared, internal)| {
                    message.replace(&format!("`{internal}"), &format!("`{declared}"))
                });
            if declared == message {
                error
            } else {
                syn::Error::new(error.span(), declared)
            }
        });
        let mut declared = errors.next().expect("an error holds one at least");
        for error in errors {
            declared.combine(error);
        }
        declared
    }

    pub(crate) fn declared_names(&self, tokens: TokenStream) -> TokenStream {
        self.params.iter().fold(tokens, |tokens, (declared, internal)| {
            rename_tokens(tokens, internal, declared)
        })
    }
}

pub(crate) fn declared_user(user: Option<&syn::Path>, parameters: Option<&Parameters>) -> syn::Result<syn::Path> {
    match (parameters, user) {
        (Some(parameters), Some(user)) => Err(syn::Error::new_spanned(
            user,
            format!(
                "a declaration generic over the host's user takes its user from its parameter `{}`: remove `user`",
                parameters.declared_user()
            ),
        )),
        (Some(parameters), None) => Ok(parameters.user()),
        (None, Some(user)) => Ok(user.clone()),
        (None, None) => Ok(syn::parse_quote!(crate::models::User)),
    }
}

// laravel-rust restores a queued job and a workflow by their type, so neither can be generic. A model that is a
// parameter has no setter that a type parameter reaches: laravel-rust's generic builders are internal, so its resource
// writes through its own `create_record` and `save_record`, and has neither a version column nor a trash.
pub(crate) fn check_generic(declaration: &Declaration) -> syn::Result<()> {
    if declaration.parameters.is_none() {
        return Ok(());
    }
    for name in ["export", "import"] {
        if let Some(function) = declaration.function(name) {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                format!(
                    "a resource generic over the host's user has no `{name}`: its queued jobs would be generic, \
                     and a queue restores a job by its type"
                ),
            ));
        }
    }
    if !declaration.generic_model {
        return Ok(());
    }
    let model = declaration.model;
    let args = declaration.args;
    let refused = [
        (args.version.as_ref().map(ToTokens::to_token_stream), "version"),
        (
            args.soft_deletes.as_ref().map(ToTokens::to_token_stream),
            "soft_deletes",
        ),
        (args.parent.as_ref().map(ToTokens::to_token_stream), "parent"),
    ];
    for (argument, name) in refused {
        if let Some(argument) = argument {
            let reason = match name {
                "version" => "its version's increment is an update through the model's own setter",
                "soft_deletes" => "a delete and a restore set the trash's column through the model's own setter",
                _ => "a nested resource reaches its records through a relation of the model",
            };
            return Err(syn::Error::new_spanned(
                argument,
                format!(
                    "a resource over the model `{}` that the host names has no `{name}`: {reason}",
                    quote!(#model)
                ),
            ));
        }
    }
    for (name, write) in [("create_record", "creates"), ("save_record", "saves")] {
        if declaration.function(name).is_none() {
            return Err(syn::Error::new_spanned(
                declaration.resource,
                format!(
                    "a resource over the model `{}` that the host names {write} its records in `fn {name}`, through \
                     the plugin's own trait: a type parameter has no setter for each column",
                    quote!(#model)
                ),
            ));
        }
    }
    Ok(())
}

fn self_arguments(self_ty: &Type) -> Option<&AngleBracketedGenericArguments> {
    let Type::Path(path) = self_ty else {
        return None;
    };
    match &path.path.segments.last()?.arguments {
        PathArguments::AngleBracketed(arguments) => Some(arguments),
        _ => None,
    }
}

fn item_name(item: &Item) -> Option<&Ident> {
    match item {
        Item::Fn(function) => Some(&function.sig.ident),
        Item::Struct(declared) => Some(&declared.ident),
        Item::Enum(declared) => Some(&declared.ident),
        Item::Trait(declared) => Some(&declared.ident),
        Item::Type(declared) => Some(&declared.ident),
        _ => None,
    }
}

fn names(tokens: TokenStream, ident: &Ident) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(found) => found == *ident,
        TokenTree::Group(group) => names(group.stream(), ident),
        _ => false,
    })
}

fn rename_tokens(tokens: TokenStream, from: &Ident, to: &Ident) -> TokenStream {
    tokens
        .into_iter()
        .map(|tree| match tree {
            TokenTree::Ident(found) if found == *from => TokenTree::Ident(Ident::new(&to.to_string(), found.span())),
            TokenTree::Group(group) => {
                let mut renamed = proc_macro2::Group::new(group.delimiter(), rename_tokens(group.stream(), from, to));
                renamed.set_span(group.span());
                TokenTree::Group(renamed)
            }
            other => other,
        })
        .collect()
}

struct Rename<'a> {
    from: &'a Ident,
    to: &'a Ident,
}

impl VisitMut for Rename<'_> {
    fn visit_ident_mut(&mut self, ident: &mut Ident) {
        if ident == self.from {
            *ident = self.to.clone();
        }
    }
}

// Items nested in an item can't name the outer item's parameters, so they stay as they are.
struct Rewrite<'a> {
    takes: &'a HashMap<Ident, Vec<&'a Ident>>,
    functions: &'a HashMap<Ident, usize>,
    structs: &'a HashMap<Ident, usize>,
    own: &'a [&'a Ident],
}

impl Rewrite<'_> {
    fn append(arguments: &mut PathArguments, params: &[&Ident]) {
        match arguments {
            PathArguments::None => *arguments = PathArguments::AngleBracketed(syn::parse_quote!(<#(#params),*>)),
            PathArguments::AngleBracketed(angle) => {
                let ends_with_them = angle.args.len() >= params.len()
                    && angle.args.iter().rev().zip(params.iter().rev()).all(|(argument, param)| {
                        matches!(argument, GenericArgument::Type(Type::Path(path)) if path.path.is_ident(*param))
                    });
                if !ends_with_them {
                    angle.args.extend(
                        params
                            .iter()
                            .map(|param| -> GenericArgument { syn::parse_quote!(#param) }),
                    );
                }
            }
            PathArguments::Parenthesized(_) => {}
        }
    }

    fn taken(&self, ident: &Ident) -> Option<&[&Ident]> {
        self.takes
            .get(ident)
            .map(Vec::as_slice)
            .filter(|taken| !taken.is_empty())
    }

    fn append_to(&self, path: &mut syn::Path) {
        if path.leading_colon.is_none()
            && path.segments.len() == 1
            && let Some(taken) = self.taken(&path.segments[0].ident)
        {
            Self::append(&mut path.segments[0].arguments, taken);
        }
    }
}

impl VisitMut for Rewrite<'_> {
    fn visit_item_mut(&mut self, _: &mut Item) {}

    fn visit_type_path_mut(&mut self, path: &mut TypePath) {
        visit_mut::visit_type_path_mut(self, path);
        if path.qself.is_none() {
            self.append_to(&mut path.path);
        }
    }

    fn visit_trait_bound_mut(&mut self, bound: &mut syn::TraitBound) {
        visit_mut::visit_trait_bound_mut(self, bound);
        self.append_to(&mut bound.path);
    }

    fn visit_item_impl_mut(&mut self, implementation: &mut ItemImpl) {
        visit_mut::visit_item_impl_mut(self, implementation);
        if let Some((path, _)) = &mut implementation.trait_ {
            self.append_to(path);
        }
    }

    fn visit_expr_path_mut(&mut self, expression: &mut ExprPath) {
        visit_mut::visit_expr_path_mut(self, expression);
        let path = &mut expression.path;
        let first = &path.segments[0].ident;
        // A type that takes the parameters, before an item of it, as `ResourceModel::query`, or a function that names
        // them in its body alone.
        let names_type = path.segments.len() > 1 && (self.own.contains(&first) || !self.functions.contains_key(first));
        let inferred = match self.functions.get(first) {
            Some(inferred) if path.segments.len() == 1 => *inferred,
            _ if names_type => 0,
            _ => return,
        };
        if expression.qself.is_none()
            && path.leading_colon.is_none()
            && path.segments[0].arguments.is_none()
            && let Some(taken) = self.taken(first)
        {
            let inferred = (0..inferred).map(|_| quote!(_));
            let taken = taken.to_vec();
            path.segments[0].arguments =
                PathArguments::AngleBracketed(syn::parse_quote!(::<#(#inferred,)* #(#taken),*>));
        }
    }

    // A struct's literal names its parameters, which a marker of them alone leaves to no inference.
    fn visit_expr_struct_mut(&mut self, expression: &mut syn::ExprStruct) {
        visit_mut::visit_expr_struct_mut(self, expression);
        let path = &mut expression.path;
        if expression.qself.is_none()
            && path.leading_colon.is_none()
            && path.segments.len() == 1
            && path.segments[0].arguments.is_none()
            && let Some(inferred) = self.structs.get(&path.segments[0].ident)
            && let Some(taken) = self.taken(&path.segments[0].ident)
        {
            let inferred = (0..*inferred).map(|_| quote!(_));
            let taken = taken.to_vec();
            path.segments[0].arguments =
                PathArguments::AngleBracketed(syn::parse_quote!(::<#(#inferred,)* #(#taken),*>));
        }
    }

    // A field's shorthand, as `ask_of` in `Policy { ask_of }`, keeps the arguments that its value takes.
    fn visit_field_value_mut(&mut self, field: &mut syn::FieldValue) {
        visit_mut::visit_field_value_mut(self, field);
        if field.colon_token.is_none()
            && matches!(&field.expr, syn::Expr::Path(path) if !path.path.segments[0].arguments.is_none())
        {
            field.colon_token = Some(Default::default());
        }
    }

    // The expressions of a macro's arguments, as `vec![..]` and `format!(..)` take them.
    fn visit_macro_mut(&mut self, invocation: &mut syn::Macro) {
        let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        if let Ok(mut arguments) = invocation.parse_body_with(parser) {
            for argument in &mut arguments {
                self.visit_expr_mut(argument);
            }
            invocation.tokens = arguments.into_token_stream();
        }
    }
}

pub(crate) fn unit_struct(ident: &Ident, parameters: Option<&Parameters>) -> TokenStream {
    match parameters {
        None => quote!(pub struct #ident;),
        Some(parameters) => {
            let generics = &parameters.generics;
            let where_clause = &generics.where_clause;
            let marked = match &parameters.params[..] {
                [(user, _)] => quote!(#user),
                params => {
                    let declared = params.iter().map(|(declared, _)| declared);
                    quote!((#(#declared,)*))
                }
            };
            quote!(pub struct #ident #generics (::core::marker::PhantomData<fn() -> #marked>) #where_clause;)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generic_resource_refuses_a_user_argument_and_what_a_queue_restores() {
        let resource = |args: TokenStream, extra: TokenStream| {
            crate::resource::expand(
                quote!(model = Board, policy = BoardPolicy, #args),
                quote!(
                    impl<U: BoardUser> halogen::ResourceHooks for BoardResource<U> {
                        fn query(query: Builder<Board>, user: Option<&U>, _: &()) -> Builder<Board> {
                            query
                        }

                        fn form(form: Form<Board>) -> Form<Board> {
                            form
                        }

                        fn table(table: Table<Board>) -> Table<Board> {
                            table
                        }

                        #extra
                    }
                ),
            )
        };
        assert!(resource(TokenStream::new(), TokenStream::new()).is_ok());

        let error = |args: TokenStream, extra: TokenStream| resource(args, extra).expect_err("refused").to_string();
        assert!(error(quote!(user = User), TokenStream::new()).contains("takes its user from its parameter `U`"));
        for (name, action) in [("export", quote!(ExportAction)), ("import", quote!(ImportAction))] {
            let function = format_ident!("{name}");
            let message = error(
                TokenStream::new(),
                quote!(fn #function(action: #action<Board>) -> #action<Board> { action }),
            );
            assert!(message.contains(&format!("has no `{name}`")), "{message}");
        }
    }

    #[test]
    fn a_resource_over_the_hosts_model_writes_through_its_hooks_alone() {
        let writes = quote!(
            async fn create_record(data: FormData<L>, _input: &(), user: &U) -> laravel::Result<L> {
                L::create_label(data).await
            }

            async fn save_record(label: L, data: FormData<L>, _input: &(), user: &U) -> laravel::Result<L> {
                L::save_label(label, data).await
            }
        );
        let resource = |args: TokenStream, extra: TokenStream| {
            crate::resource::expand(
                quote!(model = L, policy = LabelPolicy, #args),
                quote!(
                    impl<U: LabelUser, L: LabelModel> halogen::ResourceHooks for LabelResource<U, L> {
                        fn form(form: Form<L>) -> Form<L> {
                            form.components((TextInput::new(L::NAME),))
                        }

                        fn table(table: Table<L>) -> Table<L> {
                            table.columns((TextColumn::new(L::NAME),)).reorderable(L::POSITION)
                        }

                        #extra
                    }
                ),
            )
        };
        let tokens = resource(TokenStream::new(), writes.clone())
            .expect("a resource")
            .to_string();
        for expected in [
            "pub struct LabelResource < U : LabelUser , L : LabelModel >",
            "type ResourceModel < HalogenL > = HalogenL ;",
            "update_values",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }

        let error = |args: TokenStream, extra: TokenStream| resource(args, extra).expect_err("refused").to_string();
        for (args, name) in [
            (quote!(soft_deletes = L::DELETED_AT), "soft_deletes"),
            (quote!(version = L::VERSION), "version"),
        ] {
            let message = error(args, writes.clone());
            assert!(message.contains(&format!("has no `{name}`")), "{message}");
        }
        let message = error(TokenStream::new(), TokenStream::new());
        assert!(
            message.contains(
                "a resource over the model `L` that the host names creates its records in `fn create_record`"
            ),
            "{message}"
        );
        let creates = quote!(
            async fn create_record(data: FormData<L>, _input: &(), user: &U) -> laravel::Result<L> {
                L::create_label(data).await
            }
        );
        let message = error(TokenStream::new(), creates);
        assert!(message.contains("saves its records in `fn save_record`"), "{message}");
    }

    #[test]
    fn the_user_comes_first_and_the_type_takes_every_parameter() {
        let resource = |generics: TokenStream, self_ty: TokenStream| {
            crate::resource::expand(
                quote!(model = Label, policy = LabelPolicy),
                quote!(
                    impl #generics halogen::ResourceHooks for #self_ty {
                        fn form(form: Form<Label>) -> Form<Label> {
                            form
                        }

                        fn table(table: Table<Label>) -> Table<Label> {
                            table
                        }
                    }
                ),
            )
            .expect_err("refused")
            .to_string()
        };
        let message = resource(quote!(<U: LabelUser, L: LabelModel>), quote!(LabelResource<U>));
        assert!(
            message.contains("takes the host's user as its first generic parameter"),
            "{message}"
        );
        let message = resource(quote!(<U: LabelUser, L: LabelModel>), quote!(LabelResource<L, U>));
        assert!(message.contains("in their order"), "{message}");
    }
}
