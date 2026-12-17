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

/// The host's parameters of a generic declaration: its user, first, and for a resource the parameters after it, such
/// as the model that a plugin's resource takes from the application.
pub(crate) struct UserParameter {
    pub(crate) declared: Ident,
    pub(crate) generics: Generics,
    pub(crate) internal: Ident,
    // Each parameter's declared and internal names, the user's first.
    params: Vec<(Ident, Ident)>,
    forwarded: Generics,
}

impl UserParameter {
    /// The block's parameters: the user alone, or with `more` the user and the parameters after it.
    pub(crate) fn of(block: &ItemImpl, ident: &Ident, attribute: &str, more: bool) -> syn::Result<Option<Self>> {
        let generics = &block.generics;
        let arguments = self_arguments(&block.self_ty);
        if generics.params.is_empty() && generics.where_clause.is_none() && arguments.is_none() {
            return Ok(None);
        }
        let usage = if more {
            format!(
                "`{attribute}` takes the host's user as its first generic parameter, and any other after it, which                  its type takes in their order: `impl<U: TagsUser, T: TagModel> {ident}<U, T>`"
            )
        } else {
            format!(
                "`{attribute}` takes one generic parameter, the host's user, which its type takes:                  `impl<U: AnnouncementsUser> {ident}<U>`"
            )
        };
        let declared: Vec<&Ident> = generics
            .params
            .iter()
            .map(|param| match param {
                GenericParam::Type(param) => Some(&param.ident),
                _ => None,
            })
            .collect::<Option<_>>()
            .filter(|declared: &Vec<&Ident>| !declared.is_empty() && (more || declared.len() == 1))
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
            .iter()
            .map(|declared| {
                let internal = format_ident!("Halogen{}", declared, span = declared.span());
                ((*declared).clone(), internal)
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
            declared: params[0].0.clone(),
            generics: generics.clone(),
            internal: params[0].1.clone(),
            params,
            forwarded,
        }))
    }

    pub(crate) fn user(&self) -> syn::Path {
        self.internal.clone().into()
    }

    /// The internal names of the parameters after the user's.
    pub(crate) fn others(&self) -> impl Iterator<Item = &Ident> {
        self.params[1..].iter().map(|(_, internal)| internal)
    }

    /// Whether `path` is one of the host's parameters after the user's, by its internal name.
    pub(crate) fn is_other(&self, path: &syn::Path) -> bool {
        self.others().any(|internal| path.is_ident(internal))
    }

    /// `tokens` with the host's parameters after the user's called by their internal names, as the generated items
    /// call them, so that what reads the host's hooks matches what the items name.
    pub(crate) fn internal_names(&self, tokens: TokenStream) -> TokenStream {
        self.params[1..].iter().fold(tokens, |tokens, (declared, internal)| {
            rename_tokens(tokens, declared, internal)
        })
    }

    /// Makes each of `items` that names the host's parameters, by their internal names, generic over those it names,
    /// directly or through the items that it names, and names those items with them. `own` are the declaration's own
    /// types, which take every parameter.
    pub(crate) fn forward(&self, own: &[&Ident], items: TokenStream) -> syn::Result<TokenStream> {
        let mut file: syn::File = syn::parse2(items)?;
        let every: BTreeSet<usize> = (0..self.params.len()).collect();
        let mut takes: HashMap<Ident, BTreeSet<usize>> =
            own.iter().map(|ident| ((*ident).clone(), every.clone())).collect();
        let mut functions: BTreeSet<Ident> = BTreeSet::new();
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
                    if Some(ident) != name && names(tokens.clone(), ident) {
                        named.extend(taken);
                    }
                }
                if let Some(name) = name
                    && let Some(taken) = takes.get(name)
                {
                    named.extend(taken);
                }
                if named.len() > needs.len() {
                    *needs = named;
                    grew = true;
                }
                let Some(name) = name.filter(|_| !needs.is_empty()) else {
                    continue;
                };
                // A function that names a parameter in its body alone, as a hook's call does, takes it from its callers.
                if let Item::Fn(function) = item
                    && function.sig.generics.params.is_empty()
                {
                    functions.insert(name.clone());
                }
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
        let internal: Vec<&Ident> = self.params.iter().map(|(_, internal)| internal).collect();
        let takes: HashMap<Ident, Vec<&Ident>> = takes
            .into_iter()
            .map(|(ident, taken)| (ident, taken.iter().map(|at| internal[*at]).collect()))
            .collect();
        for (item, needs) in file.items.iter_mut().zip(&needs) {
            let mut rewrite = Rewrite {
                takes: &takes,
                functions: &functions,
                own,
            };
            visit_mut::visit_item_mut(&mut rewrite, item);
            if !needs.is_empty() {
                self.declare(item, needs);
            }
        }
        Ok(file.items.into_iter().map(|item| item.into_token_stream()).collect())
    }

    // Declares the parameters at `needs` on `item`, with their bounds and the predicates that name them alone.
    fn declare(&self, item: &mut Item, needs: &BTreeSet<usize>) {
        let generics = match item {
            Item::Fn(function) => &mut function.sig.generics,
            Item::Impl(implementation) => &mut implementation.generics,
            Item::Struct(declared) => &mut declared.generics,
            Item::Enum(declared) => &mut declared.generics,
            Item::Trait(declared) => &mut declared.generics,
            Item::Type(declared) => &mut declared.generics,
            _ => return,
        };
        let taken: Vec<&Ident> = needs.iter().map(|at| &self.params[*at].1).collect();
        generics.params.extend(
            self.forwarded
                .params
                .iter()
                .filter(|param| matches!(param, GenericParam::Type(param) if taken.contains(&&param.ident)))
                .cloned(),
        );
        let Some(clause) = &self.forwarded.where_clause else {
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

    pub(crate) fn declared_names(&self, tokens: TokenStream) -> TokenStream {
        self.params.iter().fold(tokens, |tokens, (declared, internal)| {
            rename_tokens(tokens, internal, declared)
        })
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

pub(crate) fn declared_user(user: Option<&syn::Path>, parameter: Option<&UserParameter>) -> syn::Result<syn::Path> {
    match (parameter, user) {
        (Some(parameter), Some(user)) => Err(syn::Error::new_spanned(
            user,
            format!(
                "a declaration generic over the host's user takes its user from its parameter `{}`: remove `user`",
                parameter.declared
            ),
        )),
        (Some(parameter), None) => Ok(parameter.user()),
        (None, Some(user)) => Ok(user.clone()),
        (None, None) => Ok(syn::parse_quote!(crate::models::User)),
    }
}

// laravel-rust restores a queued job and a workflow by their type, so neither can be generic.
pub(crate) fn check_generic(declaration: &Declaration) -> syn::Result<()> {
    if declaration.user_parameter.is_none() {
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
    functions: &'a BTreeSet<Ident>,
    own: &'a [&'a Ident],
}

impl Rewrite<'_> {
    fn append(&self, arguments: &mut PathArguments, params: &[&Ident]) {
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
}

impl VisitMut for Rewrite<'_> {
    fn visit_item_mut(&mut self, _: &mut Item) {}

    fn visit_type_path_mut(&mut self, path: &mut TypePath) {
        visit_mut::visit_type_path_mut(self, path);
        if path.qself.is_none() && path.path.leading_colon.is_none() && path.path.segments.len() == 1 {
            let segment = &mut path.path.segments[0];
            if let Some(taken) = self.taken(&segment.ident) {
                self.append(&mut segment.arguments, taken);
            }
        }
    }

    fn visit_trait_bound_mut(&mut self, bound: &mut syn::TraitBound) {
        visit_mut::visit_trait_bound_mut(self, bound);
        let path = &mut bound.path;
        if path.leading_colon.is_none() && path.segments.len() == 1 {
            let segment = &mut path.segments[0];
            if let Some(taken) = self.taken(&segment.ident) {
                self.append(&mut segment.arguments, taken);
            }
        }
    }

    fn visit_item_impl_mut(&mut self, implementation: &mut ItemImpl) {
        visit_mut::visit_item_impl_mut(self, implementation);
        if let Some((path, _)) = &mut implementation.trait_
            && path.leading_colon.is_none()
            && path.segments.len() == 1
        {
            let segment = &mut path.segments[0];
            if let Some(taken) = self.taken(&segment.ident) {
                self.append(&mut segment.arguments, taken);
            }
        }
    }

    fn visit_expr_path_mut(&mut self, expression: &mut ExprPath) {
        visit_mut::visit_expr_path_mut(self, expression);
        let path = &mut expression.path;
        let first = &path.segments[0].ident;
        // A type of the block's own, or one that takes the parameters, before an item of it, as `ResourceModel::query`.
        let names_type = path.segments.len() > 1 && (self.own.contains(&first) || !self.functions.contains(first));
        let calls_function = path.segments.len() == 1 && self.functions.contains(first);
        if expression.qself.is_none()
            && path.leading_colon.is_none()
            && (names_type || calls_function)
            && path.segments[0].arguments.is_none()
            && let Some(taken) = self.taken(first)
        {
            let taken = taken.to_vec();
            path.segments[0].arguments = PathArguments::AngleBracketed(syn::parse_quote!(::<#(#taken),*>));
        }
    }
}

pub(crate) fn unit_struct(ident: &Ident, user: Option<&UserParameter>) -> TokenStream {
    match user {
        None => quote!(pub struct #ident;),
        Some(user) => {
            let generics = &user.generics;
            let where_clause = &generics.where_clause;
            let declared = &user.declared;
            quote!(pub struct #ident #generics (::core::marker::PhantomData<fn() -> #declared>) #where_clause;)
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
}
