//! Whether a write runs in a database transaction, and the record that an update locks in its
//! transaction for the checks that must see the row it writes.

use proc_macro2::TokenStream;
use quote::quote;

use crate::args::Args;

/// The transactions' code.
pub(super) struct Transactions {
    /// Whether the writes run in a transaction: the panel's setting, read at write time, or the
    /// resource's own.
    pub(super) database: TokenStream,
    /// Whether a create runs in a transaction.
    pub(super) store: TokenStream,
    /// Whether an update runs in a transaction.
    pub(super) update: TokenStream,
    /// Declares the keys of the related records that an update's version check saw and locked.
    pub(super) declare_checked: TokenStream,
    /// Locks the record and checks `form_locked` again on it.
    pub(super) check_form_locked: Option<TokenStream>,
    /// Locks the record for the version check, unless `check_form_locked` has.
    pub(super) lock_versioned: Option<TokenStream>,
}

/// What a save writes beside its record's columns, which decides its transaction.
pub(super) struct Writes {
    pub(super) version_check: bool,
    /// The form has a tree, whose check that the record doesn't nest under itself locks rows.
    pub(super) has_tree: bool,
    /// The form links records through a `#[belongs_to_many]` field.
    pub(super) has_links: bool,
    /// The form has a has-many repeater, whose related records a save writes.
    pub(super) has_children: bool,
    /// The resource has `form_locked`, which an update checks again on the locked row.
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
        let saves = quote! {
            ::halogen::macro_support::SaveTransactions {
                has_tree: #has_tree,
                has_links: #has_links,
                has_children: #has_children,
                has_form_locked: #has_form_locked,
            }
        };
        let sends_version = match version_check {
            true => quote!(version.is_some()),
            false => quote!(false),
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
            store: quote!((#saves).create(#database_transactions)),
            update: quote!((#saves).update(#database_transactions, #sends_version)),
            database: database_transactions,
            declare_checked,
            check_form_locked,
            lock_versioned,
        }
    }
}
