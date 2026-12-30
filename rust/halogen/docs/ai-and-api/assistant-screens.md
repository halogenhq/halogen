# Assistant Screens

Let the assistant answer with a screen of tables, figures and charts that users save, pin and share.

## Introduction

A table or a chart answers some questions better than text. For those, the [assistant](assistant.md) can build a screen, such as a table of orders awaiting shipment beside a chart of weekly revenue. Your team may save the screen and open it again later:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen::assistant::Assistant;

use crate::admin::widgets::RevenuePerWeek;
use crate::models::{Conversation, Screen, User};

/// The admins share the screens that they save with the rest of the team.
fn share_screens(user: &User) -> bool {
    user.is_admin()
}

pub fn panel(panel: Panel<User>) -> Panel<User> {
    panel
        .conversations::<Conversation>()
        .screens::<Screen>()
        .assistant(
            Assistant::new()
                .share_screens_for(share_screens)
                .widget::<RevenuePerWeek>(),
        )
}
```

A saved screen holds the questions, not the answers. Each time someone opens it, the panel reads the records again with that person's own permissions.

The assistant can show screens without any setup. The methods on this page let users save them and share them, and put your own widgets on them.

## Saving screens

To let users save a screen, give the panel a table to keep them in. The assistant's install command writes it along with the tables for conversations:

```sh
laravel halogen:install --assistant
```

Run `laravel migrate` and pass the model to the panel's `screens` method:

```rs title="src/models/screen.rs"
use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A screen that a member of the team saved from the assistant: its queries, which each viewer's
/// own reads fill.
#[model(table = "halogen_screens")]
#[derive(halogen::ScreenStore)]
pub struct Screen {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    #[serde(skip)]
    pub title: Encrypted<String>,
    #[serde(skip)]
    pub screen: Encrypted<serde_json::Value>,
    pub shared: bool,
    pub pinned: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

The title and the contents are encrypted in the database. A screen belongs to the user who saved it, in one panel and one tenant.

The panel must also have an assistant. Without one, it doesn't start. If the AI provider is turned off, users can still open the screens they saved.

### What users can do with a screen

Below an answer with a screen, **Open as a page** shows it at full size and **Save** keeps a copy. The copy is private at first. Saved screens are listed under **Screens** in the sidebar, and the owner of a screen has these choices:

- **Refresh** reads the records again.
- **Pin to the sidebar** adds a link to the screen itself, below **Screens**.
- **Share with the team** lets others open it, if you allow it.
- **Rename** and **Delete** change the title or remove the screen.

If the user asks the assistant to change a saved screen, **Replace** puts the result in its place.

A user can't change a screen that a colleague shared. They may choose **Save a copy** and change their own.

## Sharing screens with the team

By default, nobody may share a screen. To let some users share theirs, pass a rule to the `share_screens_for` method. In the first example, only admins may.

A shared screen is open to everyone who may use the assistant in the same panel and tenant. If the owner also pins it, it appears in the sidebar for all of them.

:::warning
Everyone sees the same title, headings, figure labels and text on a shared screen. Only the records depend on who is looking. Read these words before you share, because the assistant may have written a number or a name into them.
:::

If a part shows records that a viewer may not see, a short notice takes its place. The other parts still work.

If you later take away someone's right to share, their shared screens stay shared. They may stop sharing a screen or delete it, but they can't rename, replace or pin it while it is shared.

Sharing needs a place to save screens. If you call `share_screens_for` without `screens`, the panel doesn't start.

## Showing your own widgets

The assistant builds its own charts from your records. If your application already calculates something in a [widget](../widgets/index.md), such as weekly revenue, you may offer that widget to the assistant. Pass it to the `widget` method, as the first example does.

The assistant finds a widget by its name and can fill in its filters. Two widgets can't have the same name. To rename one, use the `name` argument of `#[widget]`, as in `#[widget(name = "weekly-revenue")]`.

### Limiting who sees a widget

A widget may have the same options here as on a dashboard. Use the `widget_with` method, which works like `widget` and also passes you the options to set. This one shows the revenue to admins only:

```rs title="src/admin/assistant.rs"
pub fn assistant() -> Assistant<User> {
    Assistant::new().widget_with::<RevenuePerWeek>(|widget| {
        widget.visible_for(ReportPolicy::view_revenue)
    })
}
```

On a shared screen, other users see a notice in its place.

## What a screen can show

You don't build screens yourself, but it helps to know what your team can ask for. A screen has up to 12 parts, and each part is one of these:

| Part | What it shows |
|---|---|
| Table | The records of a resource, with chosen columns, an order and a group. Up to 50 rows on a page. |
| Figures | One to six numbers: a count, a sum, an average, a minimum or a maximum. |
| Chart | A line, bar, area or pie chart, by date or by group. |
| Record | One record, which opens over the page. |
| Widget | One of the widgets you offered. |
| Text | Up to 5,000 characters of Markdown. |

These rules apply to the parts:

- A figure may be compared with the days before it, over 1 to 366 days.
- A chart by date counts days, weeks, months or years, and shows up to 366 of them.
- A chart by group uses an option, a yes or no field, or a related record. Related records that the viewer can't see count under **Other**.
- Tables, figures and charts can use the filters, tabs and search of the resource's own list.
- A part takes the full width unless the assistant gives it half or a third. Where there isn't enough room, such as in the side panel, the parts appear below each other.

The assistant can use only the resources and fields you [opened to AI](resource-access.md). A field you hid never appears on a screen.

### What the model sends

Read this section only if you want to know why the assistant couldn't build a screen. The model calls a tool named `show-screen` with a `title`, an optional `description` and a list of `parts`. Each part has a `type`: `table`, `stats`, `chart`, `record`, `widget` or `text`. It may also have a `heading` and a `width` of `full`, `half` or `third`.

A part names its `resource`, and may name one of its tabs in `tab` or one of its [lenses](../resources/lenses.md) in `lens`, but not both. For a [nested resource](../resources/nested-resources.md), `parent` is the key of the record above it. These limits apply:

| Value | Longest |
|---|---|
| Title, heading or label of a figure | 120 characters |
| Description | 500 characters |
| Search | 1,000 characters |

If something is wrong, the model learns which part and why, and can try again. This happens when a column doesn't exist, when the user can't read it, or when a chart by date uses a column that isn't a date.

## Available methods

| Option | Method | Does |
|---|---|---|
| Saved screens | `Panel::screens` | Lets users save screens, and sets where they are kept. |
| Sharing | `Assistant::share_screens_for` | Lets some users share their screens. Nobody may by default. |
| Widgets | `Assistant::widget`, `Assistant::widget_with` | Offers your widgets to the assistant. |
