//! The resource's infolist, which its View page shows in place of the read-only form, and the
//! relations that its entries load.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::relations::{entry_relation, load_entry_relations};
use crate::columns::entry_relations;

/// The infolist's code.
pub(super) struct Infolist {
    /// The infolist that the constructor builds, or `None`.
    pub(super) build: TokenStream,
    /// `load_entry_relations`, which loads the relations of its entries.
    pub(super) load_relations: TokenStream,
}

impl Infolist {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let Declaration {
            model,
            model_name,
            user,
            manager,
            ..
        } = *declaration;
        let function = |name: &str| declaration.function(name);
        // Without an infolist, the View page shows the form read-only.
        let mut infolist_relations = Vec::new();
        let infolist = match function("infolist") {
            Some(infolist) if manager.is_some() => {
                return Err(syn::Error::new_spanned(
                    &infolist.sig.ident,
                    "a relation manager shows its records in its table and modals, so it has no infolist: declare \
                     `infolist` in the related model's resource",
                ));
            }
            Some(infolist) if infolist.sig.asyncness.is_some() => {
                return Err(syn::Error::new_spanned(
                    infolist.sig.asyncness,
                    format!(
                        "`infolist` lays out the entries rather than reading them, so it isn't `async`: \
                         `fn infolist(infolist: Infolist<{model_name}>) -> Infolist<{model_name}>`"
                    ),
                ));
            }
            Some(infolist) => {
                let name = &infolist.sig.ident;
                infolist_relations = entry_relations(model, infolist);
                let relations = infolist_relations.iter().map(entry_relation);
                quote!(::core::option::Option::Some(Self::#name(
                    ::halogen::entries::Infolist::with_relations([#(#relations),*])
                )))
            }
            None => quote!(::core::option::Option::None),
        };
        Ok(Self {
            build: infolist,
            load_relations: load_entry_relations(user, &infolist_relations),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn the_view_page_shows_the_infolist_with_the_relations_of_its_entries() {
        let infolist = quote!(
            impl PostResource {
                fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
                    infolist
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), infolist, |declaration| {
            let infolist = Infolist::of(declaration).unwrap();
            assert!(
                infolist
                    .build
                    .to_string()
                    .contains("Self :: infolist (:: halogen :: entries :: Infolist :: with_relations ([]))")
            );
        });
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let infolist = Infolist::of(declaration).unwrap();
                assert_eq!(infolist.build.to_string(), ":: core :: option :: Option :: None");
            },
        );
    }

    #[test]
    fn an_infolist_lays_out_its_entries_rather_than_reading_them() {
        let infolist = quote!(
            impl PostResource {
                async fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
                    infolist
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), infolist, |declaration| {
            let error = Infolist::of(declaration).err().unwrap().to_string();
            assert!(
                error.starts_with("`infolist` lays out the entries rather than reading them"),
                "{error}"
            );
        });
    }
}
