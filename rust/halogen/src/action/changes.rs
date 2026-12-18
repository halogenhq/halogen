use std::cell::RefCell;

use crate::events::ActionChange;

tokio::task_local! {
    static CHANGES: RefCell<Vec<ActionChange>>;
}

/// Reports `change`, what the running action changed beyond its record's columns, such as the roles that it gave a
/// user through another package's table. The record's [`ActionRan`](crate::events::ActionRan), or
/// [`BulkActionRan`](crate::events::BulkActionRan) for each record of a bulk run, carries it in `action_changes`, and
/// the activity log shows it after the form's fields:
///
/// ```ignore
/// async fn handle(user: &User, resource: &dyn ResourceIdentity<User>, key: &str, input: RolesInput) -> laravel::Result<ActionResult> {
///     let before = roles::of(resource, key).await?;
///     roles::sync(resource, key, &input.roles).await?;
///     action::changed(ActionChange::new("roles", "Roles", json!(before), json!(input.roles)))?;
///     Ok(ActionResult::success("Roles given."))
/// }
/// ```
///
/// # Errors
///
/// For a change without a name or a label, and outside an action's run on one record: a bulk collection action's
/// `handle`, which runs once for every record, a form action's, an action's on no record, or no run at all.
pub fn changed(change: ActionChange) -> laravel::Result<()> {
    if change.name.is_empty() || change.label.is_empty() {
        return Err(laravel::Error::msg(format!(
            "`action::changed` reports a change with a name and a label, and {:?} has {:?}",
            change.name, change.label
        )));
    }
    CHANGES
        .try_with(|changes| changes.borrow_mut().push(change))
        .map_err(|_| {
            laravel::Error::msg(
                "`action::changed` reports what an action changed of the record that it runs on, and nothing runs on \
                 one record here",
            )
        })
}

// Runs `run`, an action's run on one record, which dispatches the record's event.
pub(crate) async fn collecting<T>(run: impl Future<Output = T>) -> T {
    CHANGES.scope(RefCell::default(), run).await
}

// What the run reported so far, which its event takes.
pub(crate) fn reported() -> Vec<ActionChange> {
    CHANGES.try_with(RefCell::take).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::events::MASKED;

    #[tokio::test]
    async fn a_run_on_one_record_takes_the_changes_that_its_action_reports() {
        let roles = ActionChange::new("roles", "Roles", json!(["writer"]), json!(["writer", "editor"]));
        let ran = collecting(async {
            changed(roles.clone()).unwrap();
            reported()
        })
        .await;
        assert_eq!(ran, [roles]);
        let next = collecting(async { reported() }).await;
        assert!(next.is_empty(), "each run collects its own");
    }

    #[test]
    fn a_change_outside_a_run_on_one_record_is_an_error() {
        let error = changed(ActionChange::new("roles", "Roles", json!(null), json!(["editor"]))).unwrap_err();
        assert!(error.to_string().contains("nothing runs on one record here"), "{error}");
        assert!(reported().is_empty());
    }

    #[tokio::test]
    async fn a_change_without_a_label_is_an_error() {
        let error = collecting(async { changed(ActionChange::new("roles", "", json!(null), json!(["editor"]))) })
            .await
            .unwrap_err();
        assert!(error.to_string().contains("a name and a label"), "{error}");
    }

    #[test]
    fn a_secrets_values_are_masked_but_for_null() {
        let token = ActionChange::new("token", "Token", json!(null), json!("s3cr3t")).secret();
        assert_eq!((token.old, token.new), (json!(null), json!(MASKED)));
    }
}
