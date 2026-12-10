//! The rule modifiers that text and date fields share, as macros that each field's type expands.

/// Gives a text field the rules on its length and format, each with its client hint. A field over
/// more than text, written `text_rules!($ty<V, ..> where V: Text)`, gets them for text columns only.
macro_rules! text_rules {
    ($ty:ident $(<$($p:ident),+> where $v:ident: $bound:path)?) => {
        impl<M $($(, $p)+)?> $ty<M $($(, $p)+)?> {
            /// Allows at most `max` characters.
            pub fn max_length(mut self, max: usize) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().max_length(max);
                self
            }

            /// Requires at least `min` characters, when a value is given.
            pub fn min_length(mut self, min: usize) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().min_length(min);
                self
            }

            /// Requires exactly `length` characters, when a value is given.
            pub fn length(self, length: usize) -> Self
            $(where $v: $bound)?
            {
                self.min_length(length).max_length(length)
            }

            /// Requires a value that matches `pattern`. The browser checks the whole value against
            /// the same pattern, so anchor it, as in `^[a-z0-9]+(?:-[a-z0-9]+)*$`, for both to agree.
            /// The browser compiles it with JavaScript's `v` flag, which rejects some patterns Rust
            /// accepts, such as an unescaped `-` at the end of a class: write `[a-z\-]`.
            ///
            /// A pattern that isn't a valid regex keeps the panel from booting.
            pub fn regex(mut self, pattern: &str) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().regex(pattern);
                self
            }

            /// Requires letters only, of any script, as Laravel's `alpha` does. The browser checks
            /// it too.
            pub fn alpha(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().alpha();
                self
            }

            /// Requires letters and digits only, of any script. The browser checks it too.
            pub fn alpha_num(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().alpha_num();
                self
            }

            /// Requires letters, digits, dashes and underscores only, of any script. The browser
            /// checks it too.
            pub fn alpha_dash(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().alpha_dash();
                self
            }

            /// Requires a UUID, such as `7c9e6679-7425-40de-944b-e07fc1f90ae7`. The browser checks
            /// it too.
            pub fn uuid(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().uuid();
                self
            }

            /// Rejects a value that matches `pattern`, as Laravel's `not_regex` does.
            ///
            /// A pattern that isn't a valid regex keeps the panel from booting.
            pub fn not_regex(mut self, pattern: &str) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().not_regex(pattern);
                self
            }

            /// Requires a value that starts with one of `prefixes`, as in
            /// `starts_with(["https://", "rtmps://"])`.
            pub fn starts_with(mut self, prefixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::StartsWith,
                    ::laravel::validation::Rule::starts_with(prefixes),
                );
                self
            }

            /// Requires a value that ends with one of `suffixes`.
            pub fn ends_with(mut self, suffixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::EndsWith,
                    ::laravel::validation::Rule::ends_with(suffixes),
                );
                self
            }

            /// Rejects a value that starts with one of `prefixes`.
            pub fn doesnt_start_with(mut self, prefixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::DoesntStartWith,
                    ::laravel::validation::Rule::doesnt_start_with(prefixes),
                );
                self
            }

            /// Rejects a value that ends with one of `suffixes`.
            pub fn doesnt_end_with(mut self, suffixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::DoesntEndWith,
                    ::laravel::validation::Rule::doesnt_end_with(suffixes),
                );
                self
            }

            /// Requires ASCII characters only.
            pub fn ascii(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Ascii, ::laravel::validation::Rule::ascii());
                self
            }

            /// Requires a ULID, such as `01ARZ3NDEKTSV4RRFFQ69G5FAV`.
            pub fn ulid(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Ulid, ::laravel::validation::Rule::ulid());
                self
            }

            /// Requires a MAC address, such as `00:1A:2B:3C:4D:5E`.
            pub fn mac_address(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field
                    .rules_mut()
                    .add($crate::form::RuleKind::MacAddress, ::laravel::validation::Rule::mac_address());
                self
            }

            /// Requires an IPv4 address.
            pub fn ipv4(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::Ipv4,
                    ::laravel::validation::Rule::custom($crate::form::rules::IpVersion::V4),
                );
                self
            }

            /// Requires an IPv6 address.
            pub fn ipv6(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::Ipv6,
                    ::laravel::validation::Rule::custom($crate::form::rules::IpVersion::V6),
                );
                self
            }

            /// Requires an IPv4 or IPv6 address.
            pub fn ip(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Ip, ::laravel::validation::Rule::ip());
                self
            }

            /// Requires valid JSON text.
            pub fn json(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Json, ::laravel::validation::Rule::json());
                self
            }

            /// Requires a color such as `#f59e0b`: a `#` and 3, 4, 6 or 8 hexadecimal digits. The
            /// browser checks it too.
            pub fn hex_color(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().hex_color();
                self
            }

            /// Allows only one of `values`, as Laravel's `in` does (`in` is a Rust keyword, and
            /// laravel-rust names the rule `one_of` too). A `Select` or a `Radio` checks its options
            /// without it.
            pub fn one_of(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field
                    .rules_mut()
                    .add($crate::form::RuleKind::OneOf, ::laravel::validation::Rule::one_of(values));
                self
            }

            /// Rejects each of `values`, as Laravel's `not_in` does.
            pub fn not_one_of(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field
                    .rules_mut()
                    .add($crate::form::RuleKind::NotOneOf, ::laravel::validation::Rule::not_one_of(values));
                self
            }
        }
    };
}

pub(crate) use text_rules;

/// Gives a date field the rules that compare its date with another date field's, written
/// `date_rules!($ty<V, ..> where V: DateTime)`. The other field must be on the form, for the input
/// to hold its value.
macro_rules! date_rules {
    ($ty:ident <$($p:ident),+> where $v:ident: $bound:path) => {
        impl<M, $($p),+> $ty<M, $($p),+> where $v: $bound {
            /// Requires a date after `column`'s, as in
            /// `DateTimePicker::new(Event::ends_at).after(Event::starts_at)`.
            pub fn after<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::After,
                    ::laravel::validation::Rule::after(column.name()),
                );
                self
            }

            /// Requires a date after or equal to `column`'s.
            pub fn after_or_equal<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::AfterOrEqual,
                    ::laravel::validation::Rule::after_or_equal(column.name()),
                );
                self
            }

            /// Requires a date before `column`'s.
            pub fn before<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::Before,
                    ::laravel::validation::Rule::before(column.name()),
                );
                self
            }

            /// Requires a date before or equal to `column`'s.
            pub fn before_or_equal<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::BeforeOrEqual,
                    ::laravel::validation::Rule::before_or_equal(column.name()),
                );
                self
            }
        }
    };
}

pub(crate) use date_rules;
