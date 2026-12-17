// The generated items declare parameters of their own, such as `T` or `U`, so the host's is called by its declared name
// prefixed with `Halogen` (`HalogenU`).

use std::collections::HashSet;

use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::visit_mut::{self, VisitMut};
use syn::{
    AngleBracketedGenericArguments, ExprPath, GenericArgument, GenericParam, Generics, Ident, Item, ItemImpl,
    PathArguments, Type, TypePath,
};

use super::Declaration;

pub(crate) struct UserParameter {
    pub(crate) declared: Ident,
    pub(crate) generics: Generics,
    pub(crate) internal: Ident,
    pub(crate) forwarded: Generics,
}

impl UserParameter {
    pub(crate) fn of(block: &ItemImpl, ident: &Ident, attribute: &str) -> syn::Result<Option<Self>> {
        let generics = &block.generics;
        let arguments = self_arguments(&block.self_ty);
        if generics.params.is_empty() && generics.where_clause.is_none() && arguments.is_none() {
            return Ok(None);
        }
        let usage = format!(
            "`{attribute}` takes one generic parameter, the host's user, which its type takes: \
             `impl<U: AnnouncementsUser> {ident}<U>`"
        );
        let mut params = generics.params.iter();
        let (Some(GenericParam::Type(param)), None) = (params.next(), params.next()) else {
            return Err(syn::Error::new_spanned(generics, usage));
        };
        let declared = &param.ident;
        let takes_it = arguments.is_some_and(|arguments| {
            let mut arguments = arguments.args.iter();
            matches!(
                (arguments.next(), arguments.next()),
                (Some(GenericArgument::Type(Type::Path(path))), None) if path.qself.is_none() && path.path.is_ident(declared)
            )
        });
        if !takes_it {
            return Err(syn::Error::new_spanned(&block.self_ty, usage));
        }
        let internal = format_ident!("Halogen{}", declared, span = declared.span());
        let mut forwarded = generics.clone();
        Rename {
            from: declared,
            to: &internal,
        }
        .visit_generics_mut(&mut forwarded);
        Ok(Some(Self {
            declared: declared.clone(),
            generics: generics.clone(),
            internal,
            forwarded,
        }))
    }

    pub(crate) fn user(&self) -> syn::Path {
        self.internal.clone().into()
    }

    pub(crate) fn forward(&self, own: &[&Ident], items: TokenStream) -> syn::Result<TokenStream> {
        let mut file: syn::File = syn::parse2(items)?;
        let mut lifted: HashSet<Ident> = own.iter().map(|ident| (*ident).clone()).collect();
        let mut functions: HashSet<Ident> = HashSet::new();
        let mut forwarded = vec![false; file.items.len()];
        loop {
            for item in &mut file.items {
                let mut rewrite = Rewrite {
                    lifted: &lifted,
                    functions: &functions,
                    own,
                    param: &self.internal,
                };
                visit_mut::visit_item_mut(&mut rewrite, item);
            }
            let mut lifts_anew = false;
            for (item, forwarded) in file.items.iter_mut().zip(&mut forwarded) {
                if *forwarded || !names(item.to_token_stream(), &self.internal) {
                    continue;
                }
                *forwarded = true;
                // A function that names the parameter in its body alone, as a hook's call does, takes it from its callers.
                if let Item::Fn(function) = item
                    && function.sig.generics.params.is_empty()
                {
                    lifts_anew |= functions.insert(function.sig.ident.clone());
                }
                if let Some(ident) = self.declare(item) {
                    lifts_anew |= lifted.insert(ident);
                }
            }
            if !lifts_anew {
                break;
            }
        }
        Ok(file.items.into_iter().map(|item| item.into_token_stream()).collect())
    }

    fn declare(&self, item: &mut Item) -> Option<Ident> {
        let (generics, ident) = match item {
            Item::Fn(function) => (&mut function.sig.generics, None),
            Item::Impl(implementation) => (&mut implementation.generics, None),
            Item::Struct(declared) => (&mut declared.generics, Some(&declared.ident)),
            Item::Enum(declared) => (&mut declared.generics, Some(&declared.ident)),
            Item::Trait(declared) => (&mut declared.generics, Some(&declared.ident)),
            Item::Type(declared) => (&mut declared.generics, Some(&declared.ident)),
            _ => return None,
        };
        generics.params.extend(self.forwarded.params.iter().cloned());
        if let Some(clause) = &self.forwarded.where_clause {
            generics
                .make_where_clause()
                .predicates
                .extend(clause.predicates.iter().cloned());
        }
        ident.cloned()
    }

    pub(crate) fn declared_names(&self, tokens: TokenStream) -> TokenStream {
        rename_tokens(tokens, &self.internal, &self.declared)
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

// Items nested in an item can't name the outer item's parameter, so they stay as they are.
struct Rewrite<'a> {
    lifted: &'a HashSet<Ident>,
    functions: &'a HashSet<Ident>,
    own: &'a [&'a Ident],
    param: &'a Ident,
}

impl Rewrite<'_> {
    fn argument(&self) -> GenericArgument {
        let param = self.param;
        GenericArgument::Type(syn::parse_quote!(#param))
    }

    fn append(&self, arguments: &mut PathArguments) {
        match arguments {
            PathArguments::None => {
                let param = self.param;
                *arguments = PathArguments::AngleBracketed(syn::parse_quote!(<#param>));
            }
            PathArguments::AngleBracketed(angle) => {
                let ends_with_it = matches!(
                    angle.args.last(),
                    Some(GenericArgument::Type(Type::Path(path))) if path.path.is_ident(self.param)
                );
                if !ends_with_it {
                    angle.args.push(self.argument());
                }
            }
            PathArguments::Parenthesized(_) => {}
        }
    }
}

impl VisitMut for Rewrite<'_> {
    fn visit_item_mut(&mut self, _: &mut Item) {}

    fn visit_type_path_mut(&mut self, path: &mut TypePath) {
        visit_mut::visit_type_path_mut(self, path);
        if path.qself.is_none()
            && path.path.leading_colon.is_none()
            && path.path.segments.len() == 1
            && self.lifted.contains(&path.path.segments[0].ident)
        {
            self.append(&mut path.path.segments[0].arguments);
        }
    }

    fn visit_trait_bound_mut(&mut self, bound: &mut syn::TraitBound) {
        visit_mut::visit_trait_bound_mut(self, bound);
        let path = &mut bound.path;
        if path.leading_colon.is_none() && path.segments.len() == 1 && self.lifted.contains(&path.segments[0].ident) {
            self.append(&mut path.segments[0].arguments);
        }
    }

    fn visit_item_impl_mut(&mut self, implementation: &mut ItemImpl) {
        visit_mut::visit_item_impl_mut(self, implementation);
        if let Some((path, _)) = &mut implementation.trait_
            && path.leading_colon.is_none()
            && path.segments.len() == 1
            && self.lifted.contains(&path.segments[0].ident)
        {
            self.append(&mut path.segments[0].arguments);
        }
    }

    fn visit_expr_path_mut(&mut self, expression: &mut ExprPath) {
        visit_mut::visit_expr_path_mut(self, expression);
        let path = &mut expression.path;
        let names_own = path.segments.len() > 1 && self.own.contains(&&path.segments[0].ident);
        let calls_function = path.segments.len() == 1 && self.functions.contains(&path.segments[0].ident);
        if expression.qself.is_none()
            && path.leading_colon.is_none()
            && (names_own || calls_function)
            && path.segments[0].arguments.is_none()
        {
            let param = self.param;
            path.segments[0].arguments = PathArguments::AngleBracketed(syn::parse_quote!(::<#param>));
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
