//! The resource's hooks: whether one runs for guests, and the check that a method of the resource is
//! one of them.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{ImplItem, Type};

use super::methods::FilterMethod;

/// Whether `function`'s second parameter, the user of a hook such as `query` or a `#[filter]`
/// method, is an `Option`, as in `user: Option<&User>`, so that a guest's list runs it with `None`.
/// A hook that takes `&User` reaches no record for a guest, as a policy method that takes `&User`
/// denies one.
pub(super) fn takes_guests(function: &syn::ImplItemFn) -> bool {
    let Some(syn::FnArg::Typed(user)) = function.sig.inputs.iter().nth(1) else {
        return false;
    };
    matches!(&*user.ty, Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "Option"))
}

/// `call`, a hook's call with `user`, for a user or a guest: a hook that `takes_guests` runs with
/// `user` as it is, and one that takes `&User` runs for a user, while a guest reaches no record of
/// `builder`.
pub(super) fn hook_call(takes_guests: bool, builder: TokenStream, call: TokenStream) -> TokenStream {
    match takes_guests {
        true => call,
        false => quote! {
            match user {
                ::core::option::Option::Some(user) => #call,
                ::core::option::Option::None => reaches_nothing(#builder),
            }
        },
    }
}

/// The functions that `#[halogen::resource]` and `#[halogen::relation_manager]` read from their `impl`
/// by name.
pub(crate) const HOOKS: [&str; 50] = [
    "form",
    "table",
    "infolist",
    "query",
    "rules",
    "export",
    "import",
    "record_actions",
    "toolbar_actions",
    "index_header_actions",
    "create_header_actions",
    "edit_header_actions",
    "view_header_actions",
    "header_actions",
    "join_row_form",
    "relation_managers",
    "record_sub_navigation",
    "header_widgets",
    "footer_widgets",
    "navigation_badge",
    "badge",
    "record_title",
    "page_heading",
    "is_visible",
    "before_create",
    "after_create",
    "before_save",
    "after_save",
    "before_delete",
    "after_delete",
    "before_reorder",
    "after_reorder",
    "mutate_before_fill",
    "mutate_before_create",
    "mutate_before_save",
    "create_record",
    "save_record",
    "delete_record",
    "form_locked",
    "create_page_redirect",
    "edit_page_redirect",
    "created_notification",
    "saved_notification",
    "modify_global_search_query",
    "global_search_result_title",
    "global_search_result_details",
    "global_search_result_url",
    "global_search_result_actions",
    "mcp",
    "api",
];

/// Rejects a function whose name is a typo of a hook's, such as `fn rule`, which the macro would
/// otherwise leave uncalled: a misspelt `query` or `rules` silently drops a scope or a rule. The
/// methods that an attribute names, as `#[filter]` does, are left alone.
pub(super) fn check_hook_names(items: &[ImplItem], marked: &[&[FilterMethod]]) -> syn::Result<()> {
    let filters: Vec<&FilterMethod> = marked.iter().flat_map(|methods| methods.iter()).collect();
    for item in items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let ident = &function.sig.ident;
        let name = ident.unraw().to_string();
        if HOOKS.contains(&name.as_str()) || filters.iter().any(|filter| filter.method == *ident) {
            continue;
        }
        let closest = HOOKS
            .iter()
            .map(|hook| (edit_distance(&name, hook), hook))
            .filter(|(distance, hook)| *distance <= if hook.len() <= 5 { 1 } else { 2 })
            .min_by_key(|(distance, _)| *distance);
        if let Some((_, hook)) = closest {
            return Err(syn::Error::new_spanned(
                ident,
                format!("`{name}` isn't a function that the resource reads: did you mean `{hook}`?"),
            ));
        }
    }
    Ok(())
}

/// The optimal string alignment distance between `a` and `b`: the insertions, deletions,
/// substitutions and swaps of adjacent characters that turn one into the other.
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    rows[0] = (0..=b.len()).collect();
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut distance = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                distance = distance.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = distance;
        }
    }
    rows[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hook_runs_for_guests_when_its_user_is_an_option() {
        let hook = |function: &str| takes_guests(&syn::parse_str::<syn::ImplItemFn>(function).unwrap());
        assert!(hook(
            "fn query(query: Builder<Post>, _user: Option<&User>) -> Builder<Post> { query }"
        ));
        assert!(hook(
            "fn mine(query: Builder<Post>, user: core::option::Option<&User>, _: &FilterValue) -> Builder<Post> { query }"
        ));
        assert!(!hook(
            "fn query(query: Builder<Post>, user: &User) -> Builder<Post> { query }"
        ));
        assert!(!hook("fn sort(query: Builder<Post>) -> Builder<Post> { query }"));
    }

    #[test]
    fn edits_count_each_insertion_deletion_substitution_and_swap() {
        assert_eq!(edit_distance("rules", "rules"), 0);
        assert_eq!(edit_distance("rule", "rules"), 1);
        assert_eq!(edit_distance("qeury", "query"), 1);
        assert_eq!(edit_distance("befor_saves", "before_save"), 2);
        assert_eq!(edit_distance("label", "table"), 2);
        assert_eq!(edit_distance("mine", "form"), 4);
    }
}
