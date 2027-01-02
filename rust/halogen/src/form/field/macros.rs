// The type must be `$ty<M>`, or `$ty<M, V, ..>` when written `field!($ty<V, ..>, ..)`, with a `spec: $spec` member that
// has a `field: Field` and a `to_builtin` method.
macro_rules! field {
    ($ty:ident $(<$($v:ident),+>)?, $spec:ident) => {
        impl<M $($(, $v)+)?> $ty<M $($(, $v)+)?> {
            /// Sets the label. It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.field.set_label(label.into());
                self
            }

            /// Requires a value on both pages, both in the browser and through the `required` rule.
            pub fn required(self) -> Self {
                self.required_on($crate::form::Operation::Create)
                    .required_on($crate::form::Operation::Edit)
            }

            /// Requires a value on the create or the edit page only, such as a password that a new
            /// record needs and an edit may leave blank.
            pub fn required_on(mut self, operation: $crate::form::Operation) -> Self {
                self.spec.field.rules_mut().require_on(operation);
                self
            }

            /// Keeps a value for each of the panel's content locales, of which a switcher at the
            /// top of the form shows one or two, in a JSON column that maps each locale to its value, such
            /// as `{"en": "Hello", "vi": "Xin chào"}`. Each locale is validated on every save, with its
            /// errors under `title.vi`, a blank value removes its locale, and a locale that the panel
            /// doesn't list keeps its value. An expression reads the panel's first locale's value.
            ///
            /// The panel's [`translation_driver`]($crate::Panel::translation_driver) reads and writes
            /// the column, and the panel fails to boot without one, when the driver doesn't translate
            /// the column, and when the field's column isn't JSON.
            pub fn translatable(mut self) -> Self {
                self.spec.field.set_translatable();
                self
            }

            /// Requires a value in each of `locales` on both pages, where
            /// [`required`](Self::required) requires one in the panel's first content locale alone.
            /// The panel fails to boot when one isn't a content locale of the panel.
            pub fn required_locales<L: Into<String>>(mut self, locales: impl IntoIterator<Item = L>) -> Self {
                self.spec.field.set_required_locales(locales.into_iter().map(|locale| locale.into().replace('_', "-")).collect());
                self.required()
            }

            /// Requires a value that no other record has in the column. On edit, the record being
            /// edited doesn't count, so it can keep its own value.
            pub fn unique(mut self) -> Self {
                self.spec.field.rules_mut().unique();
                self
            }

            /// Requires a value that no other record has in the column, among the rows that `modify`
            /// leaves to check, as in `unique_where(|rule| rule.filter(Post::team_id.eq(team)))`.
            /// `modify` takes laravel-rust's `Unique` builder for the column, which ignores the edited
            /// record already.
            pub fn unique_where(
                mut self,
                modify: impl Fn(<M as $crate::macro_support::HasUniqueRule>::Unique) -> <M as $crate::macro_support::HasUniqueRule>::Unique
                    + Send
                    + Sync
                    + 'static,
            ) -> Self
            where
                M: $crate::macro_support::HasUniqueRule,
            {
                self.spec.field.rules_mut().unique();
                self.spec.field.set_unique_where(modify);
                self
            }

            /// Requires a value that no record of another model holds in `column`, as in
            /// `unique_in(User::email)`, which laravel-rust's `unique` rule checks in the database: the
            /// `unique` of a page's form, whose data is no model, or of a value that must be unique in
            /// another table. A form that edits a record ignores it when `column` is its model's, so
            /// that the record can keep its own value, and in a panel with tenants, the check keeps to
            /// the request's tenant's records when a tenant-owned resource owns the model.
            pub fn unique_in<N, C>(self, column: C) -> Self
            where
                C: $crate::macro_support::HasUniqueInRule<N> + Send + Sync + 'static,
            {
                self.unique_in_where(column, |rule| rule)
            }

            /// Requires a value that none of the records that `modify` leaves to check holds in
            /// `column`, as in `unique_in_where(Publication::slug, |rule| rule.filter(Publication::archived.eq(false)))`.
            /// `modify` takes laravel-rust's `Unique` builder for the column, which ignores the edited
            /// record already, as [`unique_in`](Self::unique_in) says.
            pub fn unique_in_where<N, C>(
                mut self,
                column: C,
                modify: impl Fn(C::Unique) -> C::Unique + Send + Sync + 'static,
            ) -> Self
            where
                C: $crate::macro_support::HasUniqueInRule<N> + Send + Sync + 'static,
            {
                self.spec.field.rules_mut().unique();
                self.spec.field.set_unique_in(column, modify);
                self
            }

            /// Requires a value that no other item of the repeater or builder holding the field has,
            /// such as a speaker's GitHub handle. The error marks the later of two items alike. A
            /// toggle or checkbox may be on in one item at most, and each option of a multiple
            /// choice may be chosen in one item at most. Blank values don't count. A form's own field,
            /// outside any list, holds one value, so the panel fails to boot when one is distinct.
            pub fn distinct(mut self) -> Self {
                self.spec.field.rules_mut().distinct();
                self
            }

            /// Requires the same value in the field named after this one with `_confirmation`, such
            /// as the extra input `UserInput::password_confirmation` for `password`.
            pub fn confirmed(mut self) -> Self {
                self.spec.field
                    .rules_mut()
                    .add($crate::form::RuleKind::Confirmed, ::laravel::validation::Rule::confirmed());
                self
            }

            /// Requires the same value as `column`'s field, as in `same(User::email)`.
            pub fn same<C: $crate::ModelColumn<M>>(mut self, column: C) -> Self {
                self.spec.field
                    .rules_mut()
                    .add_compared($crate::form::RuleKind::Same, column.name(), ::laravel::validation::Rule::same);
                self
            }

            /// Requires a value while `column`'s field holds `value`, as in
            /// `required_if(Post::status, Status::Published)`: a shorthand for
            /// `required_when(field(column).eq(value))`, which the browser checks too. It adds to the
            /// field's other `required_if` and `required_when`: any of them requires it.
            ///
            /// # Panics
            ///
            /// When `value` doesn't serialize to JSON, so that the panel fails to boot.
            #[track_caller]
            pub fn required_if<C: $crate::ModelColumn<M>>(mut self, column: C, value: impl Into<C::Value>) -> Self
            where
                C::Value: ::serde::Serialize,
            {
                let value = $crate::form::field::rule_value(value.into());
                self.spec.field.add_required_when($crate::schema::Expr::Eq {
                    field: column.name().into(),
                    value,
                });
                self
            }

            /// Requires a value unless `column`'s field holds `value`, as in
            /// `required_unless(Post::status, Status::Draft)`: a shorthand for
            /// `required_when(field(column).eq(value).not())`, which the browser checks too. It adds to
            /// the field's other `required_*` and `required_when`: any of them requires it.
            ///
            /// # Panics
            ///
            /// When `value` doesn't serialize to JSON, so that the panel fails to boot.
            #[track_caller]
            pub fn required_unless<C: $crate::ModelColumn<M>>(mut self, column: C, value: impl Into<C::Value>) -> Self
            where
                C::Value: ::serde::Serialize,
            {
                let value = $crate::form::field::rule_value(value.into());
                self.spec.field.add_required_when($crate::schema::Expr::Not {
                    expr: ::std::boxed::Box::new($crate::schema::Expr::Eq {
                        field: column.name().into(),
                        value,
                    }),
                });
                self
            }

            /// Requires a value while `column`'s field is filled, as in
            /// `required_with(Speaker::keynote)`, which the browser checks too. Each call adds a
            /// column, and any of them requires it, as Laravel's `required_with` does.
            pub fn required_with<C: $crate::ModelColumn<M>>(mut self, column: C) -> Self {
                self.spec.field.add_required_when($crate::schema::Expr::Filled {
                    field: column.name().into(),
                });
                self
            }

            /// Requires a value while `column`'s field is blank, as Laravel's `required_without` does.
            /// Each call adds a column, and any of them requires it.
            pub fn required_without<C: $crate::ModelColumn<M>>(mut self, column: C) -> Self {
                self.spec.field.add_required_when($crate::schema::Expr::Not {
                    expr: ::std::boxed::Box::new($crate::schema::Expr::Filled {
                        field: column.name().into(),
                    }),
                });
                self
            }

            /// Requires a value while `column`'s switch or checkbox is on, as Laravel's
            /// `required_if_accepted` does. The browser checks it too.
            pub fn required_if_accepted<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $crate::Boolean,
            {
                self.spec.field.add_required_when($crate::schema::Expr::IsTrue {
                    field: column.name().into(),
                });
                self
            }

            /// Requires a value other than `column`'s field's, as in `different(User::email)`.
            pub fn different<C: $crate::ModelColumn<M>>(mut self, column: C) -> Self {
                self.spec.field.rules_mut().add_compared(
                    $crate::form::RuleKind::Different,
                    column.name(),
                    ::laravel::validation::Rule::different,
                );
                self
            }

            /// Requires a value that some record of another model holds in `column`, as in
            /// `exists_in(Category::id)`, which laravel-rust's `exists` rule checks in the
            /// database.
            pub fn exists_in<N, C>(self, column: C) -> Self
            where
                C: $crate::macro_support::HasExistsRule<N> + Copy + Send + Sync + 'static,
            {
                self.exists_in_where(column, |rule| rule)
            }

            /// Requires a value that one of the records that `scope` leaves holds in `column`, as in
            /// `exists_in_where(Category::id, |rule| rule.filter(Category::archived.eq(false)))`.
            /// `scope` takes laravel-rust's `Exists` builder for the column, which reports the catalog's
            /// message in the request's locale unless the scope gives it one of its own.
            pub fn exists_in_where<N, C>(
                mut self,
                column: C,
                scope: impl Fn(C::Exists) -> C::Exists + Send + Sync + 'static,
            ) -> Self
            where
                C: $crate::macro_support::HasExistsRule<N> + Copy + Send + Sync + 'static,
            {
                self.spec.field.rules_mut().add_scoped(
                    $crate::form::RuleKind::Exists,
                    "validation.exists",
                    move |message| {
                        let rule = column.exists_rule();
                        let rule = match message {
                            Some(message) => C::exists_message(rule, message),
                            None => rule,
                        };
                        scope(rule).into()
                    },
                );
                self
            }

            /// Requires the field to be left empty, as Laravel's `prohibited` does.
            pub fn prohibited(mut self) -> Self {
                self.spec.field
                    .rules_mut()
                    .add($crate::form::RuleKind::Prohibited, ::laravel::validation::Rule::prohibited());
                self
            }

            /// Requires the field to be left empty while `column`'s field holds `value`.
            ///
            /// # Panics
            ///
            /// When `value` doesn't serialize to JSON, so that the panel fails to boot.
            #[track_caller]
            pub fn prohibited_if<C: $crate::ModelColumn<M>>(mut self, column: C, value: impl Into<C::Value>) -> Self
            where
                C::Value: ::serde::Serialize,
            {
                let value = $crate::form::field::rule_value(value.into());
                self.spec.field.rules_mut().add(
                    $crate::form::RuleKind::ProhibitedIf,
                    ::laravel::validation::Rule::prohibited_if(column.name(), value),
                );
                self
            }

            /// Requires the field to be left empty unless `column`'s field holds `value`.
            ///
            /// # Panics
            ///
            /// When `value` doesn't serialize to JSON, so that the panel fails to boot.
            #[track_caller]
            pub fn prohibited_unless<C: $crate::ModelColumn<M>>(
                mut self,
                column: C,
                value: impl Into<C::Value>,
            ) -> Self
            where
                C::Value: ::serde::Serialize,
            {
                let value = $crate::form::field::rule_value(value.into());
                self.spec.field.rules_mut().add(
                    $crate::form::RuleKind::ProhibitedUnless,
                    ::laravel::validation::Rule::prohibited_unless(column.name(), value),
                );
                self
            }

            /// Requires `column`'s field to be left empty while this one is filled. Each call adds a
            /// column.
            pub fn prohibits<C: $crate::ModelColumn<M>>(mut self, column: C) -> Self {
                self.spec.field.rules_mut().add(
                    $crate::form::RuleKind::Prohibits,
                    ::laravel::validation::Rule::prohibits([column.name()]),
                );
                self
            }

            /// Names the field `attribute` in its validation messages, rather
            /// than by its label, as in "The post title field is required."
            pub fn validation_attribute(mut self, attribute: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.field.rules_mut().set_attribute(attribute.into());
                self
            }

            /// Replaces the message of the field's rules of the kind `kind`,
            /// which may name the field as `:attribute`, as in
            /// `validation_message(RuleKind::Unique, "Another post already has this :attribute.")`.
            pub fn validation_message(
                mut self,
                kind: $crate::form::RuleKind,
                message: impl Into<$crate::i18n::Label>,
            ) -> Self {
                self.spec.field.rules_mut().set_message(kind, message.into());
                self
            }

            /// Hides the field on the create or edit page. A hidden field is neither validated nor written.
            pub fn hidden_on(mut self, operation: $crate::form::Operation) -> Self {
                self.spec.field.hide_on(operation);
                self
            }

            /// Shows the field on `operation`'s page only, or with more calls, on their pages only,
            /// and hides it on the others, as [`hidden_on`](Self::hidden_on) does.
            pub fn visible_on(mut self, operation: $crate::form::Operation) -> Self {
                self.spec.field.show_on(operation);
                self
            }

            /// Shows the field disabled on every page. A disabled field submits nothing: the server
            /// neither validates nor writes it, whatever the request sends, so an edit keeps the
            /// record's value and a create leaves the column to its database default or a hook. Its
            /// `default` only sets the value the create page shows.
            pub fn disabled(mut self) -> Self {
                self.spec.field.disable();
                self
            }

            /// Shows the field disabled on `operation`'s page, as [`disabled`](Self::disabled) does
            /// on every page.
            pub fn disabled_on(mut self, operation: $crate::form::Operation) -> Self {
                self.spec.field.disable_on(operation);
                self
            }

            /// Shows the field's value without letting the user change it. Like a disabled field, it
            /// submits nothing, and the server neither validates nor writes it.
            pub fn read_only(mut self) -> Self {
                self.spec.field.set_read_only();
                self
            }

            /// Shows the field only to the users that `ability` allows, a `#[policy]` method without
            /// a record such as `PostPolicy::publish`, which the server calls when it builds the page
            /// and again when it validates. For any other user, the pages leave the field and its
            /// value out, and the server neither validates nor writes it.
            pub fn visible_for<U, Mk>(mut self, ability: impl $crate::IntoAbility<U, (), Mk>) -> Self
            where
                U: Send + Sync + 'static,
            {
                self.spec.field.set_visible_to($crate::form::field::FieldAbility::new(ability));
                self
            }

            /// Lets only the users that `ability` allows change the field, as
            /// [`visible_for`](Self::visible_for) lets them see it. Any other user sees it read-only,
            /// and the server neither validates nor writes it.
            pub fn editable_for<U, Mk>(mut self, ability: impl $crate::IntoAbility<U, (), Mk>) -> Self
            where
                U: Send + Sync + 'static,
            {
                self.spec.field.set_editable_by($crate::form::field::FieldAbility::new(ability));
                self
            }

            /// Shows the field only while `expression` holds over the form's live values, as in
            /// `visible_when(field(Post::published).is_true())`. The browser evaluates it as the user
            /// edits the form, without a request. A hidden field submits nothing: the server, which
            /// evaluates the expression again, neither validates nor writes it.
            pub fn visible_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                self.spec.field.set_visible_when(expression.into());
                self
            }

            /// Hides the field while `expression` holds, as [`visible_when`](Self::visible_when) shows it.
            pub fn hidden_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                self.spec.field.set_hidden_when(expression.into());
                self
            }

            /// Requires a value while `expression` holds, both in the browser and on the server.
            pub fn required_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                self.spec.field.set_required_when(expression.into());
                self
            }

            /// Disables the field while `expression` holds. Like a hidden field, a disabled field
            /// submits nothing, so it is neither validated nor written, and an edit keeps its value.
            pub fn disabled_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                self.spec.field.set_disabled_when(expression.into());
                self
            }

            /// Turns the record's value into the one the edit and View pages show, such as cents
            /// into a price. Pair it with [`dehydrate_state_with`](Self::dehydrate_state_with), which turns
            /// the page's value back. Each call adds a hook after the earlier ones.
            pub fn format_state_with(
                mut self,
                format: impl Fn(::serde_json::Value) -> ::serde_json::Value + Send + Sync + 'static,
            ) -> Self {
                self.spec.field.add_format(format);
                self
            }

            /// Turns the submitted value into the one the field validates and writes, such as a
            /// price into cents. Each call adds a hook after the earlier ones.
            pub fn dehydrate_state_with(
                mut self,
                dehydrate: impl Fn(::serde_json::Value) -> ::serde_json::Value + Send + Sync + 'static,
            ) -> Self {
                self.spec.field.add_dehydrate(dehydrate);
                self
            }

            /// Changes the record's value before the edit and View pages show it, as its column's
            /// type, before any `format_state_with`, as in
            /// `after_state_hydrated(|name: String| name.to_uppercase())`. Each call adds a hook after
            /// the earlier ones.
            ///
            /// # Panics
            ///
            /// When `T` isn't the type of the field's column, so that the panel fails to boot.
            #[track_caller]
            pub fn after_state_hydrated<T: $crate::form::FormValue<Input = T>>(
                mut self,
                hook: impl Fn(T) -> T + Send + Sync + 'static,
            ) -> Self {
                self.spec.field.add_after_state_hydrated(hook);
                self
            }

            /// Changes the valid input as its column's type, once the form has validated it and
            /// before it writes it, or before the resource's hooks receive it for an extra input, as
            /// in `mutate_dehydrated_state(|email: String| email.to_lowercase())`. Each call adds a
            /// hook after the earlier ones.
            ///
            /// # Panics
            ///
            /// When `T` isn't the type of the field's column, so that the panel fails to boot.
            #[track_caller]
            pub fn mutate_dehydrated_state_with<T: $crate::form::FormValue<Input = T>>(
                mut self,
                hook: impl Fn(T) -> T + Send + Sync + 'static,
            ) -> Self {
                self.spec.field.add_mutate_dehydrated_state(hook);
                self
            }

            /// Keeps the field's value while an expression hides it: the form submits it, and the
            /// server validates and writes it, as it does a shown field's. A field that its page
            /// hides, or that is disabled or read-only, still submits nothing.
            pub fn dehydrated_when_hidden(mut self) -> Self {
                self.spec.field.set_dehydrated_when_hidden();
                self
            }

            /// Text shown in the empty input.
            pub fn placeholder(mut self, placeholder: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.field.set_placeholder(placeholder.into());
                self
            }

            /// Shows a hint below the field, or
            /// [`Text::markdown`]($crate::form::Text::markdown), which the server renders and sanitizes.
            pub fn helper_text(mut self, text: impl Into<$crate::form::Text>) -> Self {
                self.spec.field.set_helper_text(text.into());
                self
            }

            /// Shows a short note beside the label, such as "Optional", or
            /// [`Text::markdown`]($crate::form::Text::markdown).
            pub fn hint(mut self, hint: impl Into<$crate::form::Text>) -> Self {
                self.spec.field.set_hint(hint.into());
                self
            }

            /// Colors the [`hint`](Self::hint) and its icon.
            pub fn hint_color(mut self, color: $crate::Color) -> Self {
                self.spec.field.set_hint_color(color);
                self
            }

            /// Shows an icon beside the label, before the [`hint`](Self::hint).
            pub fn hint_icon(mut self, icon: $crate::Icon) -> Self {
                self.spec.field.set_hint_icon(icon);
                self
            }

            /// Gives the [`hint_icon`](Self::hint_icon) a tooltip, which the keyboard reaches too, and
            /// which screen readers read out as the icon's description.
            pub fn hint_icon_tooltip(mut self, tooltip: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.field.set_hint_icon_tooltip(tooltip.into());
                self
            }

            /// Hides the label from sight. Screen readers still read it out.
            pub fn hidden_label(mut self) -> Self {
                self.spec.field.hide_label();
                self
            }

            /// Puts the label beside the input rather than above it, from the `sm` container size up. A
            /// layout's `inline_label` does it for every field inside.
            pub fn inline_label(mut self) -> Self {
                self.spec.field.set_inline_label();
                self
            }

            /// Leaves out the mark that the label of a required field shows. The field is still
            /// required.
            pub fn without_required_mark(mut self) -> Self {
                self.spec.field.hide_required_mark();
                self
            }

            /// Shows `slot` after the label, before the hint, as in
            /// `after_label(Slot::text("Public").prefix_icon(Icon::Globe))`. Each call adds one.
            ///
            /// # Panics
            ///
            /// On [`Slot::character_count`]($crate::form::Slot::character_count), which shows under the input.
            #[track_caller]
            pub fn after_label(mut self, slot: $crate::form::Slot) -> Self {
                self.spec.field.add_after_label(slot);
                self
            }

            /// Shows `slot` under the input, after the helper text, as in
            /// `below_content(Slot::character_count())`. Each call adds one.
            pub fn below_content(mut self, slot: $crate::form::Slot) -> Self {
                self.spec.field.add_below_content(slot);
                self
            }

            /// Validates the field on the server once the user leaves it after changing it, so its
            /// error shows before the form is submitted, through a Precognition request that names
            /// it alone and writes nothing. The panel's
            /// [`FormDefaults::live_validation`]($crate::form::FormDefaults::live_validation) does
            /// it for every field.
            pub fn live_validation(mut self) -> Self {
                self.spec.field.set_live_validation(true);
                self
            }

            /// Waits for the form's submit to validate the field, even when the panel's
            /// [`FormDefaults`]($crate::form::FormDefaults) validate fields as the user leaves them.
            pub fn without_live_validation(mut self) -> Self {
                self.spec.field.set_live_validation(false);
                self
            }

            /// Focuses the field when the page opens. The first such field of the page takes it.
            pub fn autofocus(mut self) -> Self {
                self.spec.field.set_autofocus();
                self
            }

            /// Sets how many grid columns the field spans: a number at every container size, or
            /// [`Responsive`](crate::schema::Responsive) of numbers or `ColumnSpan`s.
            pub fn column_span(
                mut self,
                span: impl Into<$crate::schema::Responsive<$crate::schema::ColumnSpan>>,
            ) -> Self {
                self.spec.field.set_column_span(span.into());
                self
            }

            /// Spans every grid column, on every screen.
            pub fn column_span_full(mut self) -> Self {
                self.spec.field
                    .set_column_span($crate::schema::Responsive::all($crate::schema::ColumnSpan::Full));
                self
            }

            /// Starts the field at a grid column: a number at every container size, or
            /// [`Responsive`](crate::schema::Responsive) of them.
            pub fn column_start(mut self, start: impl Into<$crate::schema::Responsive<u8>>) -> Self {
                self.spec.field.set_column_start(start.into().map(|n| n.max(1)));
                self
            }

            /// Places it in its grid's order at every size, before the components without one below zero and
            /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
            /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
            pub fn column_order(mut self, order: impl Into<$crate::schema::Responsive<i16>>) -> Self {
                self.spec.field.set_column_order(order.into());
                self
            }

            /// Shows the form action `A` beside the field's hint, at the end of its label's row, as a
            /// link (see [`FormAction`](crate::action::FormAction)). It shows while the field does.
            pub fn hint_action<A>(mut self) -> Self
            where
                A: $crate::action::FormAction<M>,
                M: Send + Sync + 'static,
            {
                let action = $crate::macro_support::FormActionEntry::server::<A, M>(Some(self.spec.field.name()));
                self.spec.field.add_action($crate::form::field::ActionPlace::Hint, action);
                self
            }

            /// Shows `action`, which the browser runs alone, beside the field's hint (see
            /// [`ClientAction`](crate::action::ClientAction)).
            pub fn hint_client_action(mut self, action: $crate::action::ClientAction<M>) -> Self {
                let action = $crate::macro_support::FormActionEntry::client(&action);
                self.spec.field.add_action($crate::form::field::ActionPlace::Hint, action);
                self
            }

            /// Adds a validation rule for the field's input, such as `Rule::alpha_dash()`. The browser
            /// doesn't see it, so prefer a modifier such as `max_length` where there is one.
            pub fn rule(mut self, rule: impl Into<::laravel::validation::Rule>) -> Self {
                self.spec.field.rules_mut().add_custom(rule.into());
                self
            }
        }

        $crate::form::live::modifiers!($ty $(<$($v),+>)?);

        impl<M: 'static $($(, $v: 'static)+)?> $crate::form::FormComponent<M> for $ty<M $($(, $v)+)?> {
            fn into_spec(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn $crate::form::FormComponentSpec> {
                ::std::boxed::Box::new(self.spec)
            }
        }

        impl $crate::form::FormComponentSpec for $spec {
            fn to_schema(&self) -> $crate::schema::Component {
                self.to_builtin().into()
            }

            fn to_schema_for(
                &self,
                access: &$crate::form::FieldAccess,
            ) -> ::core::option::Option<$crate::schema::Component> {
                if access.is_hidden(self.field.name()) || self.field.is_filled_on_create() {
                    return ::core::option::Option::None;
                }
                let mut builtin = self.to_builtin();
                builtin.field.read_only |= access.is_read_only(self.field.name());
                if let ::core::option::Option::Some(default) = access.default_of(self.field.name()) {
                    builtin.field.default = ::core::option::Option::Some(default.clone());
                }
                let mut component: $crate::schema::Component = builtin.into();
                access.show_select_modals(&self.field, &mut component.props);
                access.show_disabled_options(self.field.name(), &mut component.props);
                access.show_new_tags(self.field.name(), &mut component.props);
                access.show_props(self.field.name(), &mut component.props);
                if let ::core::option::Option::Some(items) = self.field.items() {
                    items.show_for(self.field.name(), access, &mut component.props);
                }
                ::core::option::Option::Some(component)
            }

            fn fields(&self) -> Vec<&$crate::form::Field> {
                vec![&self.field]
            }

            fn hide_with(&mut self, layout: &$crate::schema::Visibility) {
                self.field.hide_with(layout);
            }

            fn lock_with(&mut self, layout: &$crate::form::Lock) {
                self.field.lock_with(layout);
            }

            fn form_actions(&self) -> Vec<&$crate::macro_support::FormActionEntry> {
                self.field.actions().collect()
            }
        }
    };
}

macro_rules! derived {
    ($ty:ident $(<$($v:ident),+>)?) => {
        impl<M $($(, $v)+)?> $ty<M $($(, $v)+)?> {
            /// Fills the field from `column`'s field as the user types into that one, as `using`
            /// turns its value, until the user edits this field, as in
            /// `TextInput::new(Post::slug).derive_from(Post::title, Derive::Slug)`. A field whose
            /// value isn't the one it would derive from the other's when the page opens, such as a
            /// slug edited before, starts edited. The browser derives the value, and the server
            /// validates it as any other.
            #[track_caller]
            pub fn derive_from<C>(mut self, column: C, using: $crate::form::Derive) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $crate::Text,
            {
                self.spec.field.set_derive_from(column.name(), using);
                self
            }

            /// Fills the field from `template` as the user types into the fields of `columns`,
            /// until the user edits this field, as `derive_from` does from one field: each `{}`
            /// takes the next column's value, an empty text for none, and `{{` and `}}` write a
            /// brace, as in
            /// `TextInput::new(Post::seo_title).derive_from_template((Post::title, Post::category), "{} | {}")`.
            ///
            /// # Panics
            ///
            /// When the template's `{}` don't match `columns` one for one, so that the panel fails to
            /// boot.
            #[track_caller]
            pub fn derive_from_template(mut self, columns: impl $crate::IntoModelColumns<M>, template: &str) -> Self {
                self.spec.field.set_derive_template(columns.into_names(), template);
                self
            }
        }
    };
}

macro_rules! trimmed {
    ($ty:ident $(<$($v:ident),+>)?) => {
        impl<M $($(, $v)+)?> $ty<M $($(, $v)+)?> {
            /// Removes the whitespace at the start and end of the text before the form validates
            /// it, even when the panel's [`FormDefaults`](crate::form::FormDefaults) keep it. A text
            /// field trims unless told otherwise, so this only undoes `FormDefaults::without_trim`.
            pub fn trim(mut self) -> Self {
                self.spec.field.set_trim(true);
                self
            }

            /// Keeps the whitespace at the start and end of the text, which a text field trims
            /// unless told otherwise.
            pub fn without_trim(mut self) -> Self {
                self.spec.field.set_trim(false);
                self
            }

            /// Removes each of `characters` from the text before the form validates it, and before
            /// it trims, as in `strip_characters([",", " "])` for a number typed with separators.
            /// Each call adds to the earlier ones.
            pub fn strip_characters(mut self, characters: impl IntoIterator<Item = impl Into<String>>) -> Self {
                self.spec.field
                    .add_strip_characters(characters.into_iter().map(Into::into));
                self
            }
        }
    };
}

pub(crate) use {derived, field, trimmed};
