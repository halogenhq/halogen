---
title: Assistant Screens
description: Let the assistant answer with a screen of tables, figures and charts that users save, pin and share.
type: how-to
related:
  - ai-and-api/assistant
  - ai-and-api/resource-access
  - widgets/dashboards
  - shared/assistant-protocol
prerequisites:
  - ai-and-api/assistant
---

## Introduction

Some questions are better answered with a table or a chart than with text. The [assistant](assistant.md) can build a screen for them, such as a table of orders awaiting shipment beside a chart of weekly revenue. Your team may save the screen and open it again later:

::include[../../rust/examples/shop/docs/integrations/src/screens.rs#integrations/screens/assistant]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/screens/admin/assistant.go#integrations/screens/assistant]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/screens/assistant]{meta='title="app/Providers/AdminPanelProvider.php"'}

A saved screen holds the questions, not the answers. Each time someone opens it, the panel reads the records again with that person's own permissions.

The assistant can show screens without any setup. You need the methods on this page to let users save them, share them or see your own widgets on them.

## Saving screens

To let users save a screen, :rust[give the panel a place to keep them. The assistant's install command writes it along with the tables for conversations:]:go[give the panel a place to keep them. The assistant's install command writes it along with the tables for conversations:]:php[call the panel's `screens` method, as the first example does. The table comes with the [assistant's migration](assistant.md#creating-the-tables), so there is nothing else to add.]

::::rust
```sh
laravel halogen:install --assistant
```

Run `laravel migrate` and pass the model to the panel's `screens` method:
::::

::::go
```sh
laravel halogen:install --assistant
```

Add the lines it prints to `All` in `database/migrations/migrations.go` and run `laravel migrate`. Then pass a store with the name of the table to the panel's `Screens` method, as the first example does. This is the migration:
::::

::include[../../rust/examples/shop/src/models/screen.rs#integrations/screens/model]{meta='title="src/models/screen.rs"'}

::include[../../go/examples/shop/database/migrations/screens.go#integrations/screens/model]{meta='title="database/migrations/screens.go"'}

The title and the contents are encrypted in the database. A screen belongs to the user who saved it, in one panel and one tenant.

The panel must also have an assistant, or it doesn't start. If the AI provider is turned off, users can still open the screens they saved.

### What users can do with a screen

Below an answer with a screen, **Open as a page** shows it at full size and **Save** keeps a copy. The copy is private at first. Saved screens are listed under **Screens** in the sidebar, and the owner of a screen has these choices:

- **Refresh** reads the records again.
- **Pin to the sidebar** adds a link to the screen itself, below **Screens**.
- **Share with the team** lets others open it, if you allow it.
- **Rename** and **Delete** do what they say.

If the user asks the assistant to change a saved screen, **Replace** puts the result in its place.

If a user opens a screen that a colleague shared, they can't change it. They may choose **Save a copy** and change their own.

## Sharing screens with the team

By default, nobody may share a screen. To let some users share theirs, pass :rust[a rule]:go[a rule]:php[the name of a gate] to the :rust[`share_screens_for`]:go[`ShareScreensFor`]:php[`shareScreensFor`] method. In the first example, only admins may. A user who loses this right may still stop sharing their screens.:php[ This is the gate:]

::include[../../php/examples/shop/docs/app/Integrations/Assistant/ScreenServiceProvider.php#integrations/screens/assistant]{meta='title="app/Providers/AppServiceProvider.php"'}

A shared screen is open to everyone who may use the assistant in the same panel and tenant. If the owner also pins it, it appears in the sidebar for all of them.

:::warning
Everyone sees the same title, headings, figure labels and text on a shared screen. Only the records depend on who is looking. Read these words before you share, because the assistant may have written a number or a name into them.
:::

If a part shows records that a viewer may not see, a short notice takes its place. The other parts still work.

If you later take away someone's right to share, their shared screens stay shared. They can't rename, replace or pin a screen while it is shared.

Sharing needs a place to save screens. If you call :rust[`share_screens_for`]:go[`ShareScreensFor`]:php[`shareScreensFor`] without :rust[`screens`]:go[`Screens`]:php[`screens`], the panel doesn't start.

## Showing your own widgets

The assistant builds its own charts from your records. If your application already calculates something in a [widget](../widgets/index.md), such as weekly revenue, you may offer that widget to the assistant using the :rust[`widget`]:go[`Widgets`]:php[`widget`] method. The first example does so.

The assistant finds a widget by its name and can fill in its filters. Two widgets can't have the same name. To rename one, use :rust[the `name` argument of `#[widget]`, as in `#[widget(name = "weekly-revenue")]`]:go[the widget's `Name` method]:php[the widget's `name` method]. :php[If the widget has filters, pass their class as the second argument, as in `widget(ShopOverview::class, ShopFilters::class)`.]

### Limiting who sees a widget

A widget may have the same options here as on a dashboard. :rust[Use the `widget_with` method, which works like `widget` and also passes you the options to set.]:go[Set them on the widget you pass to `Widgets`.]:php[Create the widget with `make`, set them and pass it to `widget`.] For example, this one shows the revenue to admins only:php[, using the `view-revenue` gate]:

::include[../../rust/examples/shop/docs/integrations/src/screens.rs#integrations/screens/widget-with]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/screens/admin/widget.go#integrations/screens/widget-with]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/screens/widget-with]{meta='title="app/Providers/AdminPanelProvider.php"'}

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

A figure may be compared with the days before it, over 1 to 366 days. A chart by date counts days, weeks, months or years, and shows up to 366 of them. A chart by group uses an option, a yes or no field, or a related record. If the viewer can't see some of the related records, they count under **Other**.

Tables, figures and charts can use the filters, tabs and search of the resource's own list. Each part takes the full width unless the assistant places it at half or a third. Where there isn't enough room, such as in the side panel, the parts appear below each other.

The assistant can only use the resources and fields you [opened to AI](resource-access.md). A field you hid never appears on a screen.

### What the model sends

You need this section only if you want to know why the assistant couldn't build a screen. The model calls a tool named `show-screen` with a `title`, an optional `description` and a list of `parts`. Each part has a `type`: `table`, `stats`, `chart`, `record`, `widget` or `text`. It may also have a `heading` and a `width` of `full`, `half` or `third`.

A part names its `resource` and the tab or [lens](../resources/lenses.md) in `read`. For a [nested resource](../resources/nested-resources.md), `parent` is the key of the record above it. These limits apply:

| Value | Longest |
|---|---|
| Title, heading or label of a figure | 120 characters |
| Description | 500 characters |
| Search | 1,000 characters |

If something is wrong, the model learns which part and why, and can try again. This happens when a column doesn't exist, when the user can't read it, or when a chart by date uses a column that isn't a date.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Saved screens | `Panel::screens` | `Panel.Screens`, `assistant.NewScreens` | `Panel::screens` | Lets users save screens, and sets where they are kept. |
| Sharing | `Assistant::share_screens_for` | `Assistant.ShareScreensFor` | `Assistant::shareScreensFor` | Lets some users share their screens. Nobody may by default. |
| Widgets | `Assistant::widget`, `Assistant::widget_with` | `Assistant.Widgets` | `Assistant::widget` | Offers your widgets to the assistant. |
