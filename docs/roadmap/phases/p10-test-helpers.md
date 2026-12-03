# P10: Test helpers

- **Milestone:** M3
- **Status:** in progress
- **Depends on:** P5; T10.2 depends on R3; T10.3 depends on P8 and P13

`halogen::testing` lets host apps test panels with Filament's assertion vocabulary in Rust form (D10), on top of laravel-rust's `assert_inertia()`.

| Task | Scope | Status |
|---|---|---|
| T10.1 | `AssertableHalogenPage`:<br>- built on `assert_inertia()`, without requiring the component to exist in the host's `resources/js/pages`;<br>- request helpers `app.halogen().index::<PostResource>()`, `.store(json)` and the rest;<br>- a testing guide | done |
| T10.2 | Assertions use Filament's names, renamed in R3.3:<br>- `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records`;<br>- `assert_table_column_exists`, `assert_table_filter_exists`;<br>- `assert_form_field_exists`, `assert_form_field_does_not_exist`, `assert_form_field_hidden`/`visible`, `assert_form_field_disabled`/`enabled` (Filament 6 deprecated `assertFormFieldIsDisabled`), `assert_form_field_read_only`, evaluating the fields' conditions over the page's values;<br>- `assert_has_form_errors`, `assert_has_no_form_errors`;<br>- `assert_notified(Status, ..)`, `assert_record_allowed`/`assert_record_forbidden(RecordAbility, key)`;<br>- request helpers `.search()`, `.sort()`, `.filter()` | done |
| T10.3 | Action helpers, typed by the P8 action trait (D26): `call_action::<Publish>(&post, PublishInput { .. })`, `call_bulk_action::<PublishSelected>(&keys, input)` and `assert_record_action_visible::<Publish>(&post)`/`hidden`. `DatabaseNotificationAssertions` on the notification fake, from P13 T13.5: `assert_database_notification_sent::<Notification>(&user, \|notification\| ..)` and `assert_database_notification_not_sent`. | done |
| T10.4 | Typed test input: `FormData::<Post>::new().set(Post::title, "Hi").set(Post::published, true)`, with `set<C: ModelColumn<Post>>(col, v: impl IntoInput<<C::Value as FormValue>::Input>)` (`crates/halogen/src/model_column.rs`, `crates/halogen/src/form/input.rs`). `store` and `update`, and a relation manager's, take `FormData<M>` instead of `impl Serialize`; actions take their typed `Input` (T10.3). Raw JSON stays only for negative tests, as `store_raw` and `update_raw`. Owns `crates/halogen/src/testing/{form_data.rs (new), panel.rs}`.<br>Design:<br>- `FormValue::encode`, the inverse of `decode`, writes each value as the form sends it, since `Password` isn't `Serialize`;<br>- `IntoInput` rather than `Into`, so that text fills an `Option<String>` and a wrong type gets its own diagnostic, not a list of `From` impls that changes with the dependencies;<br>- `set_relationship(Post::tags, keys)`, `set_virtual(name, text)` and `version(token)` for the keys that no column holds;<br>- `OwnedBy::Related` types a relation manager's `FormData`. | done |

Every async feature ships a fake-based assertion in `halogen::testing` in the same change (D35): `assert_write_event` with P22, `assert_record_broadcast` with P38, and `assert_action_queued` and `assert_bulk_batch` with P39.

## Acceptance

- The demo tests use the helpers, and the testing guide documents them.
- Passing a value of the wrong type to `FormData::set`, or a column of another model, fails to compile (trybuild).
