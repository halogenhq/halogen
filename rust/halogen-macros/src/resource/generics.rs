//! A resource, a relation manager or a schema page generic over the host's user, which a plugin
//! crate declares with ordinary Rust on the `impl` block, as in
//! `impl<U: AnnouncementsUser> AnnouncementResource<U>`: the expansion forwards the parameter and
//! its bounds into each item that it generates, as axum's extractors stay generic over their state,
//! so that the host implements the plugin's trait for its user and names `AnnouncementResource<User>`.
//!
//! The generated code calls the parameter by a name of its own, the declared one prefixed with
//! `Halogen` (`HalogenU`), since the generated items declare generic parameters of their own, such as
//! `T` or `U`, that the declared name could shadow.

use std::collections::HashSet;

use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::visit_mut::{self, VisitMut};
use syn::{
    AngleBracketedGenericArguments, ExprPath, GenericArgument, GenericParam, Generics, Ident, Item, ItemImpl,
    PathArguments, Type, TypePath,
};

use super::Declaration;

/// The type parameter of a declaration generic over the host's user.
pub(crate) struct UserParameter {
    /// The parameter as the block declares it, `U`.
    pub(crate) declared: Ident,
    /// The block's generics as declared, with their bounds, which the declared struct takes.
    pub(crate) generics: Generics,
    /// The parameter as the generated code names it, `HalogenU`.
    pub(crate) internal: Ident,
    /// The block's generics under the internal name, which each generated item takes.
    pub(crate) forwarded: Generics,
}

impl UserParameter {
    /// The user parameter of `block`, an `impl` under `attribute` of `ident`, if it is generic:
    /// one type parameter, which the self type takes as its only argument, as in
    /// `impl<U: AnnouncementsUser> AnnouncementResource<U>`.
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

    /// The user's type in the generated code, `HalogenU`.
    pub(crate) fn user(&self) -> syn::Path {
        self.internal.clone().into()
    }

    /// `items`, the generated items, with the parameter forwarded: each path to a type of `own`,
    /// which the expansion declares generic, takes the parameter, and each item that then names it
    /// declares it with its bounds. A struct, an enum or a trait that names it takes it as its last
    /// generic parameter, and so does each type path to it, until no item takes it anew.
    pub(crate) fn forward(&self, own: &[&Ident], items: TokenStream) -> syn::Result<TokenStream> {
        let mut file: syn::File = syn::parse2(items)?;
        let mut lifted: HashSet<Ident> = own.iter().map(|ident| (*ident).clone()).collect();
        let mut forwarded = vec![false; file.items.len()];
        loop {
            for item in &mut file.items {
                let mut rewrite = Rewrite {
                    lifted: &lifted,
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

    /// Declares the parameter on `item`, and returns the name of a type or trait that takes it as
    /// it does.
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

    /// `tokens` with the internal name back to the declared one, for an item that a reader sees as
    /// the block wrote it, such as the declared struct.
    pub(crate) fn declared_names(&self, tokens: TokenStream) -> TokenStream {
        rename_tokens(tokens, &self.internal, &self.declared)
    }

    /// `tokens` with the declared name to the internal one, for an argument of the macro's that the
    /// generated code reads, such as a record page's `resource = BoardResource<U>`.
    pub(crate) fn internal_names(&self, tokens: TokenStream) -> TokenStream {
        rename_tokens(tokens, &self.declared, &self.internal)
    }
}

/// The user's type: the block's user parameter, or else `user`, `crate::models::User` by default. A
/// block generic over the user takes it from its parameter rather than from `user`.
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

/// Refuses what a resource generic over the user can't have: the export and the import, whose
/// queued jobs and workflow laravel-rust restores by their type, so that none of them can be generic.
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

/// The arguments of the self type's last segment, if it has any.
fn self_arguments(self_ty: &Type) -> Option<&AngleBracketedGenericArguments> {
    let Type::Path(path) = self_ty else {
        return None;
    };
    match &path.path.segments.last()?.arguments {
        PathArguments::AngleBracketed(arguments) => Some(arguments),
        _ => None,
    }
}

/// Whether `tokens` hold the identifier `ident`.
fn names(tokens: TokenStream, ident: &Ident) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(found) => found == *ident,
        TokenTree::Group(group) => names(group.stream(), ident),
        _ => false,
    })
}

/// `tokens` with each identifier `from` renamed `to`.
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

/// Renames the declared parameter in the generics' bounds and where clause.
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

/// Gives each type path to a type that takes the parameter its argument, and each expression path
/// through a type of `own` its turbofish, as `AnnouncementResource::<HalogenU>::new()`, whose
/// parameter nothing else would infer. Items nested in an item can't name the outer item's
/// parameter, so it leaves them as they are.
struct Rewrite<'a> {
    lifted: &'a HashSet<Ident>,
    own: &'a [&'a Ident],
    param: &'a Ident,
}

impl Rewrite<'_> {
    fn argument(&self) -> GenericArgument {
        GenericArgument::Type(Type::Path(TypePath {
            qself: None,
            path: self.param.clone().into(),
        }))
    }

    /// Appends the parameter to `arguments`, unless they end with it.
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
        if let Some((_, path, _)) = &mut implementation.trait_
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
        if expression.qself.is_none()
            && path.leading_colon.is_none()
            && path.segments.len() > 1
            && self.own.contains(&&path.segments[0].ident)
            && path.segments[0].arguments.is_none()
        {
            let param = self.param;
            path.segments[0].arguments = PathArguments::AngleBracketed(syn::parse_quote!(::<#param>));
        }
    }
}

/// The struct that a generic declaration's expansion declares, `pub struct #ident<U: Bound> { .. }`,
/// with `fields`, or a unit struct that holds the parameter with no field of its own.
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

    fn parameter(block: TokenStream) -> syn::Result<Option<UserParameter>> {
        let block: ItemImpl = syn::parse2(block).expect("the block parses");
        UserParameter::of(&block, &format_ident!("BoardResource"), "#[halogen::resource]")
    }

    #[test]
    fn a_block_generic_over_the_user_names_its_parameter_and_bounds() {
        assert!(parameter(quote!(impl BoardResource {})).unwrap().is_none());
        let user = parameter(quote!(
            impl<U: BoardUser> BoardResource<U> where U: Clone {}
        ))
        .unwrap()
        .unwrap();
        assert_eq!(user.declared, "U");
        assert_eq!(user.internal, "HalogenU");
        assert_eq!(user.forwarded.to_token_stream().to_string(), "< HalogenU : BoardUser >");
        assert_eq!(
            user.forwarded.where_clause.to_token_stream().to_string(),
            "where HalogenU : Clone"
        );
    }

    #[test]
    fn a_block_takes_one_type_parameter_that_its_type_takes() {
        for block in [
            quote!(
                impl<U: BoardUser, C> BoardResource<U, C> {}
            ),
            quote!(
                impl<'a> BoardResource<'a> {}
            ),
            quote!(
                impl<U: BoardUser> BoardResource {}
            ),
            quote!(
                impl<U: BoardUser> BoardResource<Vec<U>> {}
            ),
            quote!(impl BoardResource<User> {}),
        ] {
            let error = parameter(block).err().expect("refused").to_string();
            assert!(
                error.contains("takes one generic parameter, the host's user"),
                "{error}"
            );
        }
    }

    #[test]
    fn the_parameter_reaches_each_item_that_names_it() {
        let user = parameter(quote!(
            impl<U: BoardUser> BoardResource<U> {}
        ))
        .unwrap()
        .unwrap();
        let resource = format_ident!("BoardResource");
        let items = quote! {
            impl ::halogen::Resource<HalogenU> for BoardResource {}

            impl BoardResource {
                fn new() -> Self {
                    BoardResource::build()
                }
            }

            struct Bound<'a> {
                manager: &'a BoardResource,
            }

            impl Bound<'_> {}

            async fn allows(user: &HalogenU) -> bool {
                true
            }

            trait PickAbility<M> {
                fn pick(self, user: &HalogenU);
            }

            impl<A, M> PickAbility<M> for A {
                fn pick(self, user: &HalogenU) {}
            }

            impl<U, R> PolicyFallback<U, R> for BoardPolicy {}

            fn untouched(query: Builder<Board>) -> Builder<Board> {
                query
            }
        };
        let forwarded = user.forward(&[&resource], items).unwrap().to_string();
        for expected in [
            "impl < HalogenU : BoardUser > :: halogen :: Resource < HalogenU > for BoardResource < HalogenU >",
            "impl < HalogenU : BoardUser > BoardResource < HalogenU >",
            "BoardResource :: < HalogenU > :: build ()",
            "struct Bound < 'a , HalogenU : BoardUser > { manager : & 'a BoardResource < HalogenU > , }",
            "impl < HalogenU : BoardUser > Bound < '_ , HalogenU > { }",
            "async fn allows < HalogenU : BoardUser > (user : & HalogenU)",
            "trait PickAbility < M , HalogenU : BoardUser >",
            "impl < A , M , HalogenU : BoardUser > PickAbility < M , HalogenU > for A",
            "impl < U , R > PolicyFallback < U , R > for BoardPolicy { }",
            "fn untouched (query : Builder < Board >)",
        ] {
            assert!(forwarded.contains(expected), "{expected} in {forwarded}");
        }
    }

    #[test]
    fn a_generic_resource_forwards_its_parameter_and_refuses_what_a_queue_restores() {
        let resource = |args: TokenStream, extra: TokenStream| {
            crate::resource::expand(
                quote!(model = Board, policy = BoardPolicy, #args),
                quote!(
                    impl<U: BoardUser> BoardResource<U> {
                        fn query(query: Builder<Board>, user: &U) -> Builder<Board> {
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
        let tokens = resource(TokenStream::new(), TokenStream::new()).unwrap().to_string();
        for expected in [
            "impl < U : BoardUser > BoardResource < U > {",
            "pub struct BoardResource < U : BoardUser > {",
            "impl < U : BoardUser > :: core :: default :: Default for BoardResource < U >",
            "impl < HalogenU : BoardUser > :: halogen :: Resource < HalogenU > for BoardResource < HalogenU >",
            "impl < HalogenU : BoardUser > :: halogen :: ModelResource for BoardResource < HalogenU >",
            "type User = HalogenU ;",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }
        assert!(!tokens.contains("QueuedRun"), "{tokens}");
        assert!(!tokens.contains("crate :: models :: User"), "{tokens}");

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
    fn the_declared_struct_keeps_the_declared_name() {
        let user = parameter(quote!(
            impl<U: BoardUser> BoardResource<U> {}
        ))
        .unwrap()
        .unwrap();
        let tokens = user.declared_names(quote!(relation_managers: Vec<RelationManager<HalogenU>>));
        assert_eq!(tokens.to_string(), "relation_managers : Vec < RelationManager < U > >");
        assert_eq!(
            unit_struct(&format_ident!("BoardPage"), Some(&user)).to_string(),
            "pub struct BoardPage < U : BoardUser > (:: core :: marker :: PhantomData < fn () -> U >) ;"
        );
    }
}
