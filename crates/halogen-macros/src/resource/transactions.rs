//! Whether a write runs in a database transaction, and the record that an update locks in its
//! transaction for the checks that must see the row it writes.

use proc_macro2::TokenStream;
use quote::quote;

use crate::args::Args;

/// The transactions' code.
pub(super) struct Transactions {
    /// Whether the writes run in a transaction: the panel's setting, or the resource's own.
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
    pub(super) fn of(args: &Args, writes: Writes) -> Self {
        let Writes {
            version_check,
            has_tree,
            has_links,
            has_children,
            has_form_locked,
        } = writes;
        let database_transactions = match args.database_transactions {
            Some(enabled) => quote!({
                let _ = database_transactions;
                #enabled
            }),
            None => quote!(database_transactions),
        };
        // A save that sends a version always runs in a transaction, even with the panel's transactions
        // off, since the row's lock lasts only until the transaction ends: without one, two saves from
        // the same version could both pass the check.
        let update_transactions = if version_check {
            quote!(#database_transactions || version.is_some())
        } else {
            database_transactions.clone()
        };
        // A save that links records through a `#[belongs_to_many]` field, or writes those of a has-many
        // repeater, always runs in a transaction too, so that a sync or a related record that fails
        // rolls the whole write back. An update with a tree does as well, since the locks of its check
        // that the record doesn't nest under itself last only until the transaction ends.
        let update_transactions = match has_tree {
            true => quote!({
                let _ = #update_transactions;
                true
            }),
            false => update_transactions,
        };
        let (store_transactions, update_transactions) = if !has_links && !has_children {
            let update_transactions = match has_form_locked {
                true => quote!({
                    let _ = #update_transactions;
                    true
                }),
                false => update_transactions,
            };
            (database_transactions.clone(), update_transactions)
        } else {
            (
                quote!({
                    let _ = #database_transactions;
                    true
                }),
                quote!({
                    let _ = #update_transactions;
                    true
                }),
            )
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
            database: database_transactions,
            store: store_transactions,
            update: update_transactions,
            declare_checked,
            check_form_locked,
            lock_versioned,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn writes() -> Writes {
        Writes {
            version_check: true,
            has_tree: false,
            has_links: false,
            has_children: false,
            has_form_locked: false,
        }
    }

    #[test]
    fn a_save_that_sends_a_version_or_writes_related_records_runs_in_a_transaction() {
        let args = Args::parse(quote!(model = Post, policy = PostPolicy)).unwrap();
        let plain = Transactions::of(&args, writes());
        assert_eq!(plain.store.to_string(), "database_transactions");
        assert_eq!(
            plain.update.to_string(),
            "database_transactions || version . is_some ()"
        );
        assert!(plain.check_form_locked.is_none() && plain.lock_versioned.is_some());

        let linked = Transactions::of(
            &args,
            Writes {
                has_links: true,
                ..writes()
            },
        );
        assert!(linked.store.to_string().ends_with("true }"), "{}", linked.store);

        let locked = Transactions::of(
            &args,
            Writes {
                has_form_locked: true,
                ..writes()
            },
        );
        assert!(locked.check_form_locked.is_some() && locked.lock_versioned.is_none());

        let args = Args::parse(quote!(model = Post, policy = PostPolicy, database_transactions = false)).unwrap();
        assert!(Transactions::of(&args, writes()).database.to_string().contains("false"));
    }
}
