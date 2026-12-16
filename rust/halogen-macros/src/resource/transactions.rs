use proc_macro2::TokenStream;
use quote::quote;

use crate::args::Args;

pub(super) struct Transactions {
    pub(super) database: TokenStream,
    pub(super) store: TokenStream,
    pub(super) update: TokenStream,
    pub(super) declare_checked: TokenStream,
    pub(super) check_form_locked: Option<TokenStream>,
    pub(super) lock_versioned: Option<TokenStream>,
}

pub(super) struct Writes {
    pub(super) version_check: bool,
    // Its check that the record doesn't nest under itself locks rows.
    pub(super) has_tree: bool,
    pub(super) has_links: bool,
    pub(super) has_children: bool,
    // An update checks it again on the locked row.
    pub(super) has_form_locked: bool,
}

impl Transactions {
    pub(super) fn of(args: &Args, user: &syn::Path, writes: Writes) -> Self {
        let Writes {
            version_check,
            has_tree,
            has_links,
            has_children,
            has_form_locked,
        } = writes;
        let declared = match args.database_transactions {
            Some(enabled) => quote!(::core::option::Option::Some(#enabled)),
            None => quote!(::core::option::Option::None),
        };
        let database_transactions = quote!(::halogen::macro_support::database_transactions::<#user>(#declared).await);
        let saves = |form: TokenStream| {
            quote! {
                ::halogen::macro_support::SaveTransactions {
                    has_tree: #has_tree,
                    has_links: #has_links,
                    has_children: #has_children,
                    has_form_locked: #has_form_locked,
                    has_files: ::halogen::macro_support::takes_files(#form, imported),
                }
            }
        };
        let (creates, updates) = (saves(quote!(declared)), saves(quote!(&self.form)));
        let sends_version = if version_check {
            quote!(version.is_some())
        } else {
            quote!(false)
        };
        // The keys of the related records that an update's version check saw and locked, which its
        // has-many repeaters' items pair with.
        let declare_checked = match (!has_children, version_check) {
            (true, _) => TokenStream::new(),
            (false, true) => quote!(let mut checked_children = ::core::option::Option::None;),
            (false, false) => quote!(let checked_children = ::core::option::Option::None;),
        };
        // Inside the write's transaction, the row stays locked until it ends, so that no other save
        // comes between the checks and the write. The locked row is authorized again, since a save that
        // came first may have taken it out of the user's reach.
        let lock_record = quote! {
            record = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
            trace.authorize(allows(scope, user, &record, ::halogen::RecordAbility::Update)).await?.authorize()?;
        };
        let check_form_locked = has_form_locked.then(|| {
            quote! {
                #lock_record
                if let ::core::option::Option::Some(reason) = form_locked(&record, user).await {
                    return ::core::result::Result::Err(::laravel::abort_with(409, reason));
                }
            }
        });
        let lock_versioned = (!has_form_locked).then(|| lock_record.clone());
        Self {
            store: quote!((#creates).create(#database_transactions)),
            update: quote!((#updates).update(#database_transactions, #sends_version)),
            database: database_transactions,
            declare_checked,
            check_form_locked,
            lock_versioned,
        }
    }
}
