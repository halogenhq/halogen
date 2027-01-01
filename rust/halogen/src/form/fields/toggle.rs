use std::marker::PhantomData;

use super::checkbox::consent;
use crate::form::{DefaultWith, Field, FormValue, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema::{self, Color, Icon};

/// An on/off switch, bound to a `bool` column. It starts off, so a create that leaves it out
/// writes `false`. Its label sits beside it unless [`without_inline`](Self::without_inline) puts it above.
pub struct Toggle<M> {
    spec: ToggleSpec,
    model: PhantomData<fn() -> M>,
}

struct ToggleSpec {
    field: Field,
    on_icon: Option<Icon>,
    off_icon: Option<Icon>,
    on_color: Option<Color>,
    off_color: Option<Color>,
    inline: bool,
    accepted: bool,
    declined: bool,
}

impl<M> std::fmt::Debug for Toggle<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Toggle")
            .field("inline", &self.spec.inline)
            .field("accepted", &self.spec.accepted)
            .field("declined", &self.spec.declined)
            .finish_non_exhaustive()
    }
}

impl<M> Toggle<M> {
    /// A toggle that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        let mut field = Field::of(&column, false);
        field.set_json_schema(<bool as FormValue>::json_schema);
        field.set_default(false.into());
        Self {
            spec: ToggleSpec {
                field,
                on_icon: None,
                off_icon: None,
                on_color: None,
                off_color: None,
                inline: true,
                accepted: false,
                declined: false,
            },
            model: PhantomData,
        }
    }

    /// Sets whether the switch starts on, which a create also writes when the input leaves it out.
    pub fn default(mut self, on: bool) -> Self {
        self.spec.field.set_default(on.into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.is_editor()))`. A create also writes it when
    /// the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U: Send + Sync + 'static>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = bool> + Send + Sync + 'static,
    ) -> Self {
        self.spec.field.set_default_with(default, |on| Some(on.into()));
        self
    }

    /// Shows `icon` in the switch while it is on, such as `Icon::Eye`.
    pub fn on_icon(mut self, icon: Icon) -> Self {
        self.spec.on_icon = Some(icon);
        self
    }

    /// Shows `icon` in the switch while it is off, such as `Icon::EyeOff`.
    pub fn off_icon(mut self, icon: Icon) -> Self {
        self.spec.off_icon = Some(icon);
        self
    }

    /// Colors the switch while it is on. It is `Color::Primary` by default.
    pub fn on_color(mut self, color: Color) -> Self {
        self.spec.on_color = Some(color);
        self
    }

    /// Colors the switch while it is off. It is `Color::Gray` by default.
    pub fn off_color(mut self, color: Color) -> Self {
        self.spec.off_color = Some(color);
        self
    }

    /// Puts the label above the switch, where other fields' labels sit, rather than beside it.
    pub fn without_inline(mut self) -> Self {
        self.spec.inline = false;
        self
    }
}

impl ToggleSpec {
    fn to_builtin(&self) -> schema::Toggle {
        schema::Toggle {
            field: self.field.base(),
            on_icon: self.on_icon,
            off_icon: self.off_icon,
            on_color: self.on_color,
            off_color: self.off_color,
            inline: self.inline,
            accepted: self.accepted,
        }
    }
}

field!(Toggle, ToggleSpec);
consent!(Toggle, "toggle");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponentSpec;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_toggle_starts_off_unless_it_has_a_default() {
        let off = Toggle::new(Post::PUBLISHED);
        assert_eq!(off.spec.field.default_value(), Some(&json!(false)));
        assert!(!off.spec.field.is_nullable());
        assert!(off.spec.field.rules().is_empty());

        let on = Toggle::new(Post::PUBLISHED).default(true).label("Live");
        assert_eq!(
            serde_json::to_value(on.spec.to_schema()).unwrap(),
            json!({ "component": "Toggle", "name": "published", "label": "Live", "required": false, "default": true })
        );
    }

    #[test]
    fn a_toggle_shows_its_states_with_icons_and_colors() {
        let toggle = Toggle::new(Post::PUBLISHED)
            .on_icon(Icon::Eye)
            .off_icon(Icon::EyeOff)
            .on_color(Color::Success)
            .off_color(Color::Danger)
            .without_inline();
        let schema = serde_json::to_value(toggle.spec.to_schema()).unwrap();
        assert_eq!(
            (&schema["onIcon"], &schema["offIcon"]),
            (&json!("eye"), &json!("eye-off"))
        );
        assert_eq!(
            (&schema["onColor"], &schema["offColor"], &schema["inline"]),
            (&json!("success"), &json!("danger"), &json!(false))
        );
    }

    #[test]
    fn an_accepted_toggle_must_be_on_and_a_declined_one_off() {
        let rules = |toggle: Toggle<Post>| -> Vec<String> {
            toggle
                .spec
                .field
                .rules()
                .iter()
                .map(|rule| format!("{rule:?}"))
                .collect()
        };
        let terms = Toggle::new(Post::PUBLISHED).accepted().accepted();
        let schema = serde_json::to_value(terms.spec.to_schema()).unwrap();
        assert_eq!(schema["accepted"], json!(true));
        assert_eq!(rules(terms), [format!("{:?}", laravel::validation::Rule::accepted())]);
        assert_eq!(
            rules(Toggle::new(Post::PUBLISHED).declined()),
            [format!("{:?}", laravel::validation::Rule::declined())]
        );
    }

    #[test]
    #[should_panic(expected = "the `published` toggle can't be both accepted and declined")]
    fn a_toggle_cant_be_both_accepted_and_declined() {
        let _ = Toggle::new(Post::PUBLISHED).declined().accepted();
    }
}
