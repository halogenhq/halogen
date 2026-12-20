use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{ImplItemFn, parse_quote};

use super::Declaration;

// The hooks that build or word a page, which a resource without pages has none of.
const PAGE_HOOKS: [&str; 29] = [
    "configured_table",
    "lenses",
    "infolist",
    "export",
    "import",
    "index_header_actions",
    "create_header_actions",
    "edit_header_actions",
    "view_header_actions",
    "relation_managers",
    "record_sub_navigation",
    "header_widgets",
    "footer_widgets",
    "navigation_badge",
    "page_heading",
    "record_heading",
    "form_locked",
    "create_page_redirect",
    "edit_page_redirect",
    "created_notification",
    "saved_notification",
    "mutate_before_fill",
    "before_reorder",
    "after_reorder",
    "modify_global_search_query",
    "global_search_result_title",
    "global_search_result_details",
    "global_search_result_url",
    "global_search_result_actions",
];

// The hooks that change or write the form's values, which a resource without pages has none of: its input fills the
// record.
const FORM_HOOKS: [&str; 4] = [
    "mutate_before_create",
    "mutate_before_save",
    "create_record",
    "save_record",
];

/// The form and the table that the resource declares, or an empty one of each for a resource without pages.
pub(super) struct Pages {
    pub(super) form: ImplItemFn,
    pub(super) table: ImplItemFn,
}

impl Pages {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let (form, table) = (declaration.function("form"), declaration.function("table"));
        let Declaration {
            args,
            resource,
            model_name,
            ..
        } = *declaration;
        if declaration.manager.is_some() {
            return Ok(Self {
                form: declaration.required("form", "Form")?.clone(),
                table: declaration.required("table", "Table")?.clone(),
            });
        }
        match (form, table, &args.representation) {
            (Some(form), Some(table), None) => Ok(Self {
                form: form.clone(),
                table: table.clone(),
            }),
            (Some(_), Some(_), Some(representation)) => Err(syn::Error::new_spanned(
                representation,
                "`representation` is the shape of a resource without pages: this one's records read as its pages \
                 show them, which `ApiAccess::representation` replaces for the HTTP API",
            )),
            (Some(_), None, _) => Err(syn::Error::new_spanned(
                resource,
                format!(
                    "`#[halogen::resource]` needs `fn table(table: Table<{model_name}>) -> Table<{model_name}>` beside \
                     `fn form`: a resource has its pages with both, and none without either"
                ),
            )),
            (None, Some(_), _) => Err(syn::Error::new_spanned(
                resource,
                format!(
                    "`#[halogen::resource]` needs `fn form(form: Form<{model_name}>) -> Form<{model_name}>` beside \
                     `fn table`: a resource has its pages with both, and none without either"
                ),
            )),
            (None, None, None) => Err(syn::Error::new_spanned(
                resource,
                format!(
                    "a resource without `fn form` and `fn table` has no pages, so its records read as the type that \
                     `representation = ..` names, which `From<&{model_name}>` builds, or give it both"
                ),
            )),
            (None, None, Some(_)) => {
                refuse_page_parts(declaration)?;
                Ok(Self {
                    form: parse_quote!(
                        fn form() {}
                    ),
                    table: parse_quote!(
                        fn table() {}
                    ),
                })
            }
        }
    }
}

fn refuse_page_parts(declaration: &Declaration) -> syn::Result<()> {
    let Declaration { args, resource, .. } = *declaration;
    for name in PAGE_HOOKS {
        if let Some(hook) = declaration.function(name) {
            return Err(syn::Error::new_spanned(
                &hook.sig.ident,
                format!("a resource without pages has nothing for `{name}` to build or word: remove it"),
            ));
        }
    }
    for name in FORM_HOOKS {
        if let Some(hook) = declaration.function(name) {
            return Err(syn::Error::new_spanned(
                &hook.sig.ident,
                format!(
                    "a resource without pages has no form values for `{name}`: its `input` fills the record, and \
                     `before_create` and `before_save` take it"
                ),
            ));
        }
    }
    let spanned: [(&str, Option<&dyn ToTokens>); 8] = [
        (
            "navigation_icon",
            args.navigation_icon.as_ref().map(|it| it as &dyn ToTokens),
        ),
        (
            "navigation_group",
            args.navigation_group.as_ref().map(|it| it as &dyn ToTokens),
        ),
        (
            "navigation_sort",
            args.navigation_sort.as_ref().map(|it| it as &dyn ToTokens),
        ),
        (
            "navigation_parent_item",
            args.navigation_parent_item.as_ref().map(|it| it as &dyn ToTokens),
        ),
        (
            "navigation_active_icon",
            args.navigation_active_icon.as_ref().map(|it| it as &dyn ToTokens),
        ),
        (
            "max_content_width",
            args.max_content_width.as_ref().map(|it| it as &dyn ToTokens),
        ),
        ("autosave", args.autosave.as_ref().map(|it| it as &dyn ToTokens)),
        ("cluster", args.cluster.as_ref().map(|it| it as &dyn ToTokens)),
    ];
    for (name, argument) in spanned {
        if let Some(argument) = argument {
            return Err(syn::Error::new_spanned(
                argument,
                format!("a resource without pages has no page for `{name}`: remove it"),
            ));
        }
    }
    let flags = [
        ("simple", args.simple),
        ("discussions", args.discussions),
        ("without_projection", args.without_projection),
        ("without_sticky_form_actions", args.without_sticky_form_actions),
        ("parent", args.parent.is_some()),
        ("configuration", args.configuration.is_some()),
        ("globally_searchable_attributes", args.global_search.is_some()),
    ];
    for (name, declared) in flags {
        if declared {
            return Err(syn::Error::new_spanned(
                resource,
                format!("a resource without pages has no page for `{name}`: remove it"),
            ));
        }
    }
    Ok(())
}

/// The engine's check of the whole input of a resource without pages, which no form validates: none for one with
/// pages.
pub(super) fn check_input(declaration: &Declaration) -> TokenStream {
    let input = match (&declaration.args.representation, &declaration.args.input) {
        (Some(_), Some(input)) => input,
        _ => return TokenStream::new(),
    };
    quote_spanned! {input.span()=>
        fn check_input<'a>(
            &'a self,
            values: &'a Map<String, Value>,
            record: ::core::option::Option<&'a ::halogen::ErasedRecord<'a>>,
        ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
            ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                let rules = [
                    <#input as ::laravel::validation::Validate>::declared_rules(),
                    ::halogen::macro_support::ResourceEngine::rules(self, record)?,
                ];
                ::halogen::macro_support::check_input::<#input>(values, rules).await
            }))
        }
    }
}

/// The exposures of a resource without pages, which read its records as its representation unless they replace it.
pub(super) fn represented(declaration: &Declaration) -> TokenStream {
    let Some(representation) = &declaration.args.representation else {
        return TokenStream::new();
    };
    let resource = declaration.resource;
    let writes = match &declaration.args.input {
        Some(input) => quote_spanned! {input.span()=>
            let ai = ::halogen::macro_support::taking::<#input>(ai);
            let api = ::halogen::macro_support::taking::<#input>(api);
        },
        None => quote! {
            for (hook, exposure) in [("ai", &ai), ("api", &api)] {
                let writes = [::halogen::ai::Operation::Create, ::halogen::ai::Operation::Update]
                    .iter()
                    .any(|operation| exposure.allows(operation));
                if writes {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens creating or updating a record, which a resource without pages writes \
                         from its `input = ..` alone: name the input, or open neither",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        },
    };
    quote_spanned! {representation.span()=>
        let ai = ::halogen::macro_support::represented::<ResourceModel, #representation>(ai);
        let api = ::halogen::macro_support::represented::<ResourceModel, #representation>(api);
        #writes
    }
}

/// The fill of a create's or an update's builder from the whole input of a resource without pages.
pub(super) fn fill(declaration: &Declaration, kind: &TokenStream) -> TokenStream {
    match (&declaration.args.representation, &declaration.args.input) {
        (Some(_), Some(input)) => quote_spanned!(input.span()=> let #kind = #kind.fill(input);),
        _ => TokenStream::new(),
    }
}
