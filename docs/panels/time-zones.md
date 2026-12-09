---
title: Time zones and formatting
description: Choose panel and per-user time zones, and format dates, numbers and money for each reader.
type: how-to
related:
  - panels/languages
  - forms/date-time-picker
  - tables/text-column
  - resources/exports
  - dashboards-and-widgets/charts
prerequisites:
  - panels
filament: Timezones
---

Display instants on the user's clock and format dates, numbers and money for their locale.

Before you start: read [Translate a panel](languages.md) for request locale selection.

## Set the panel's time zone

Pass an IANA zone name to `Panel::timezone`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .timezone("America/New_York")
}
# fn main() {}
```

The default is UTC. The zone controls instant columns and entries, instant picker input, date-filter day boundaries, minute and hour chart labels, and exported timestamps. Date-filter boundaries account for daylight-saving transitions.

Day, week, month and year trend buckets use UTC. An evening order in the configured zone can therefore belong to the next UTC day's bucket. An invalid panel zone fails boot with a message beginning ``the panel's time zone: `America/New_Yrok` isn't a time zone of the IANA database``.

## Give each user their own zone

Resolve a zone from the logged-in user:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy;
# pub fn panel() -> Panel<User> {
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .timezone("America/New_York")
    .timezone_using(|user: &User| user.timezone.clone())
# }
# fn main() {}
```

`None` or an invalid user zone falls back to the panel zone. Guests use that default too. Hidden request context carries the selected zone into queued exports and other dispatched work.

## Pin one field or column to a zone

Set the zone on a picker in the resource's form:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;

use crate::models::Order;

# fn placed_at() -> DateTimePicker<Order, laravel::time::Timestamp> {
DateTimePicker::new(Order::placed_at).timezone("America/New_York").required()
# }
# fn main() {}
```

Instant pickers display their zone beside the input, interpret date bounds there and submit UTC instants. Set a column's zone in the resource's table:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::TextColumn;

use crate::models::Order;

# fn placed() -> TextColumn<Order, laravel::time::Timestamp> {
TextColumn::new(Order::placed_at).date_time().timezone("America/New_York")
# }
# fn main() {}
```

Both methods panic during construction for invalid zones or zone-free calendar and wall-time columns. Setting a picker's zone twice also panics. A `civil::Date` or `civil::DateTime` preserves its calendar or wall-clock value everywhere.

[`DateTimePicker` and `DatePicker`](../forms/date-time-picker.md) and [`TextColumn`](../tables/text-column.md) describe the remaining options.

## Read the zone in your code

Use `halogen::i18n::timezone()` when a widget or page needs local calendar boundaries:

```rust,standalone_crate {title="src/admin/widgets/orders_by_day.rs"}
# use app::*;
use halogen::i18n::timezone;

use crate::models::Order;

/// The local calendar day, with English weekday and month names.
pub fn placed_on(order: &Order) -> String {
    order.placed_at.to_zoned_datetime(timezone()).strftime("%A %-d %B").to_string()
}
# fn main() {}
```

Outside a panel request it returns UTC. This Rust formatter uses English weekday and month names; panel translations don't change them.

A component reads the same zone and formatting locale from the renderer:

```tsx {title="resources/js/components/placed-at.tsx"}
import { formatDate } from '@halogenhq/core';
import { useFormattingLocale, useTimeZone } from '@halogenhq/react';

export function PlacedAt({ at }: { at: string }) {
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    return <time dateTime={at}>{formatDate('dateTime', at, { timeZone, locale })?.text}</time>;
}
```

Passing both to `formatDate` keeps the component's instant display consistent with panel columns.

## Write numbers in the reader's locale

Set a formatting locale separately from the interface language when needed:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .formatting_locale("es-ES")
        .formatting_locale_using(|_request: &laravel::http::Request, user: Option<&User>| {
            user.and_then(|user| user.locale.clone())
        })
}
# fn main() {}
```

The request language supplies formatting by default. `formatting_locale` sets a panel override; `formatting_locale_using` resolves one per request, like [`locale_using`](languages.md#choose-the-locale-per-request). Malformed defaults fail boot; malformed resolver results fall back to the configured formatting default or request language.

Columns, entries, stats, summaries, chart axes, pickers and notification timestamps use this locale. A value can override it with `locale`, including a `TextColumn`, entry, stat or chart. Read it through `halogen::i18n::formatting_locale()` in Rust or `useFormattingLocale()` in a component. Outside a request the Rust helper returns `en`.

Number inputs, editable number columns and money fields parse locale separators. Unreadable input produces a field error rather than zero. Declare a money input with its ISO 4217 currency code:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};

use crate::models::Order;

fn form(form: Form<Order>) -> Form<Order> {
    form.components((TextInput::new(Order::total).money("USD").required(),))
}
# fn main() {}
```

`TextInput::money("USD")` supplies the locale's currency placement and decimal formatting. An explicit money mask uses the separators declared by that mask. Exports store numeric and date values rather than localized display text, leaving spreadsheet formatting to the reader's application.

## See also

- How-to: [Export records](../resources/exports.md)
- How-to: [Translate a panel](languages.md)
- Reference: [`TextColumn`](../tables/text-column.md)
