# Halogen Email Texts for Laravel Rust

Let your team word the emails that your application sends, in each language, from your [Halogen](https://halogenhq.dev) panel.

## Install

You need Halogen at the same version, and Laravel's `minijinja` feature, which renders the emails.

```shell
cargo add halogen-email-texts
```

Run `laravel migrate`, which creates the `halogen_email_texts` table.

Say who reads the texts and who changes them:

```rust
impl halogen_email_texts::EmailTextsUser for User {
    fn can_view_email_texts(&self) -> bool {
        self.is_staff()
    }

    fn can_manage_email_texts(&self) -> bool {
        self.is_admin()
    }

    fn test_email_address(&self) -> Option<String> {
        Some(self.email.clone())
    }
}
```

## Declare an email

The tags are an enum. Each is a value that only your code knows, and its serde name is what a text holds, as `{{ customer_name }}`:

```rust
use halogen::{HasLabel, HasOptions};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, HasLabel, HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum OrderTag {
    CustomerName,
    OrderNumber,
    TrackButton,
}
```

Your mailable implements `EmailText` and builds its message from a `Text`:

```rust
use halogen::i18n::Label;
use halogen::rich_content::MergeTagValue;
use halogen_email_texts::{DefaultText, EmailText, Text, button};
use laravel::lang;
use laravel::mail::{Mailable, Message};

pub struct OrderShipped {
    pub order: Order,
    pub text: Text<Self>,
}

impl EmailText for OrderShipped {
    type Tag = OrderTag;

    const NAME: &'static str = "order-shipped";
    const REQUIRED_TAGS: &'static [OrderTag] = &[OrderTag::TrackButton];
    const HTML_TAGS: &'static [OrderTag] = &[OrderTag::TrackButton];

    fn label() -> Label {
        "Order shipped".into()
    }

    fn description() -> Option<Label> {
        Some("It goes out as the parcel leaves.".into())
    }

    fn default_text() -> DefaultText {
        DefaultText::new(
            lang::get!("Your order {{ order_number }} is on its way"),
            lang::get!("<p>Hi {{ customer_name }},</p><p>{{ track_button }}</p>"),
        )
    }

    fn value(&self, tag: OrderTag) -> laravel::Result<MergeTagValue> {
        match tag {
            OrderTag::CustomerName => Ok(self.order.customer_name.as_str().into()),
            OrderTag::OrderNumber => Ok(self.order.number.as_str().into()),
            OrderTag::TrackButton => button(&lang::get!("Track your order"), &self.order.tracking_url),
        }
    }

    async fn sample(text: Text<Self>) -> laravel::Result<Self> {
        Ok(Self { order: Order::sample(), text })
    }
}

impl Mailable for OrderShipped {
    fn build(&self) -> laravel::Result<Message> {
        self.text.message(self)
    }
}
```

| Item | What it says |
|---|---|
| `NAME` | The email's name in the table and in the address of its page |
| `REQUIRED_TAGS` | The tags that a text must keep |
| `HTML_TAGS` | The tags whose value is HTML, such as a button. Only the body takes them |
| `VIEW` | The view around the body. Laravel's mail layout, unless you name one of yours |
| `label`, `description` | What the team calls the email, and when it goes out |
| `default_text` | The text that goes out until the team writes one |
| `value` | What a tag says in this email. The body escapes text, and takes `Html` as it is |
| `sample` | An email with made-up values, for the preview and the test. Use no customer's data |

The default text is in the language that `lang::locale()` names, so `lang::get!` translates it. Its body is HTML. `value` and `sample` run in the same language.

`text.message(self)` returns Laravel's `Message`. Add attachments, tags or a reply address to it.

Add the plugin to the panel, in `src/admin/mod.rs`:

```rust
use halogen_email_texts::EmailTexts;

Panel::new(AdminPolicy::view_panel).plugin_with(
    EmailTexts::default()
        .email::<OrderShipped>()
        .locale("en", "English")
        .locale("vi", "Tiếng Việt"),
)
```

## Send it

Load the texts, then send the mailable in the reader's language:

```rust
let text = Text::load().await?;
mail::to(&order.email).locale(&order.locale).queue(OrderShipped { order, text }).await?;
```

`load` reads from the cache, at most once in a request. Laravel builds a queued email when you queue it, so a text that changes later doesn't change that email.

## Which text goes out

The first of these that there is:

1. The team's text in the reader's language, or in that language without its region: `pt` for `pt-BR`.
2. Your code's default, if it has the reader's language.
3. The team's text in the application's fallback language.
4. Your code's default in the fallback language.

A text that names a tag that you removed, or that lacks one that you require, isn't sent. The next one is, the error is in the log, and the email's page says what is wrong.

## The pages

Each email has a page in **Email texts**, with a row for each language:

| Text | What goes out |
|---|---|
| Default | The next text in the order above, which the row shows |
| Changed | The team's text |
| Needs attention | The next text too, because the team's has a tag that is gone or lacks one that the email needs |

Open a language to change its subject and body. Type `{{` or use the menu to add a tag. The preview under the form follows what you type, and **Default text** shows what goes out without a text of this language.

| Action | What it does |
|---|---|
| Send a test | Sends the text that goes out, with the sample's values and `[Test]` before the subject, at most ten times a minute. Unsaved changes aren't in it. If it fails, the application's log says why |
| Reset to default | Removes the team's text in this language |

If two people save at the same time, the second save doesn't overwrite the first.

A mailable whose `build` adds a recipient of its own sends the test there too.

## Options

| Setter | What it does |
|---|---|
| `email::<E>()` | Adds an email. Call it once for each |
| `locale(tag, name)` | Adds a language. Without any, the texts are in the panel's `content_locale`s, or in the languages that it speaks |
| `tenant_texts()` | Gives each tenant texts of its own |
| `navigation_group("Website")` | Puts the pages in this sidebar group, in place of their own cluster |
| `cluster::<C>()` | Puts them in your cluster |

## Tenants

With `tenant_texts()`, each tenant words its own emails. A tenant without a text sends the application's, then your code's. Name the tenant as you load:

```rust
let text = Text::load_tenant(order.shop_id).await?;
```

In a panel with tenants and without `tenant_texts()`, the texts are the whole application's. Let only your own staff change them.

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel::authorize_with`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `EmailTextsPolicy::view_any`, `EmailTextsPolicy::view` | Reading the texts | `can_view_email_texts` |
| `EmailTextsPolicy::update`, `ResetText::authorize` | Changing a text and resetting it | `can_manage_email_texts` |
| `SendTest::authorize` | Sending a test to any address | `can_send_test_emails`, which is `can_manage_email_texts` unless you write it |

If your panel has an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), it records who changed which text.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/rust/docs/0.x/localization):

```json
{
    "Email texts": "Textos de correo"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A body holds text, links, headings, lists and quotes, and no images. Put your logo in the mail layout.
- The preview loads only the images that the panel's content security policy allows.
- Your code decides which emails there are and when they go out.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
