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

Display instants in the store's time zone or each user's zone. Format numbers and money in the reader's locale.

Before you start: read [Translate a panel](languages.md), since the request's locale also decides how numbers and dates are written.

## Set the panel's time zone

`Panel::timezone` sets the zone for displaying and entering instants. It takes an IANA name. For a store shipping from New York:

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

The zone covers:

- the date and time columns and entries, such as the orders' **Placed** column;
- the pickers of instants, which read what the user types as a time in the zone;
- the days that date filters compare, from the zone's midnights, through a daylight-saving gap too;
- the times that label a chart's trend by the minute or the hour;
- the timestamps that exports write.

The default is UTC, the zone of Laravel for Rust's clock. Trends bucket days, weeks, months and years in UTC. An order placed at 9 p.m. in New York therefore counts toward the next UTC day. A name that the zone database lacks fails the boot, with a message that starts ``the panel's time zone: `America/New_Yrok` isn't a time zone of the IANA database``.

## Give each user their own zone

`timezone_using(|user| ..)` resolves a logged-in user's zone. Read Shop's `User::timezone` so staff in Madrid see orders on Madrid's clock:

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

A user whose zone is `None`, or a name that the database lacks, gets the panel's zone, as guests do. The request keeps the zone in hidden context. Queued exports inherit it.

## Pin one field or column to a zone

A picker of an instant shows the zone beside its input and sends the instant in UTC. Its `min_date` and `max_date` are days in that zone. `DateTimePicker::timezone` pins one picker to a zone of its own, in the resource's `form`, so an order is placed on the shop's clock wherever the person who types it sits:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;

use crate::models::Order;

# fn placed_at() -> DateTimePicker<Order, laravel::time::Timestamp> {
DateTimePicker::new(Order::placed_at).timezone("America/New_York").required()
# }
# fn main() {}
```

`TextColumn::timezone` does the same for a column, in the resource's `table`:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::TextColumn;

use crate::models::Order;

# fn placed() -> TextColumn<Order, laravel::time::Timestamp> {
TextColumn::new(Order::placed_at).date_time().timezone("America/New_York")
# }
# fn main() {}
```

Both panic during panel construction for an unknown zone or a calendar date or wall-time column. A picker also panics if its zone is set twice. A `civil::Date` column, such as a birthday, and a `civil::DateTime` column, a wall time, belong to no zone and read the same everywhere. [`DateTimePicker` and `DatePicker`](../forms/date-time-picker.md) and [`TextColumn`](../tables/text-column.md) list their other options.

## Read the zone in your code

`halogen::i18n::timezone()` gives your code the request's zone, or UTC outside a request. A widget or a custom page that sorts orders into days uses it, so its days match the panel's columns:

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

The Rust formatter above uses fixed English names. It doesn't translate them through the panel's catalog.

A React component reads the zone with `useTimeZone()` from `@halogenhq/react`, and hands it to `formatDate` from `@halogenhq/core`, so a moment reads as it does in the panel's own columns:

```tsx {title="resources/js/components/placed-at.tsx"}
import { formatDate } from '@halogenhq/core';
import { useFormattingLocale, useTimeZone } from '@halogenhq/react';

export function PlacedAt({ at }: { at: string }) {
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    return <time dateTime={at}>{formatDate('dateTime', at, { timeZone, locale })?.text}</time>;
}
```

## Write numbers in the reader's locale

The request's locale is also its formatting locale, so a member of the team who reads Spanish sees a total of 2,500.50 dollars as "2500,50 US$", and one who reads English sees "$2,500.50". Columns, entries, stats, summaries, chart axes, pickers and notification timestamps use it, regardless of the browser's language. `halogen::i18n::formatting_locale()` reads it in Rust, and `useFormattingLocale()` from `@halogenhq/react` reads it in a component. Outside a panel request the Rust helper returns `en`.

`formatting_locale` sets a locale for numbers and dates apart from the language, for a panel in English with Spanish numbers:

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

`formatting_locale_using(|request, user| ..)` picks one per request, as [`locale_using`](languages.md#choose-the-locale-per-request) picks the language. A malformed language tag fails the boot. One value can pin its own locale wherever it shows: `TextColumn::locale("es-ES")` on a column, and the same `locale` on an entry, a stat and a chart. A resolver that returns a malformed tag falls back to the panel's formatting locale; with no formatting override, the request's language supplies it.

A number field reads the locale's separators too. A number column's input and `TextInput::money("USD")` accept "2.500,50" from a reader of Spanish, and submit the number 2500.50, which the server validates as any other. Text that the locale can't read is an error on the field, never a zero:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};

use crate::models::Order;

fn form(form: Form<Order>) -> Form<Order> {
    form.components((TextInput::new(Order::total).money("USD").required(),))
}
# fn main() {}
```

A currency is an ISO 4217 code, as `money("USD")` takes it. Exports keep numbers and dates as values, not formatted text, so a spreadsheet shows them in its own locale.

## See also

- How-to: [Translate a panel](languages.md)
- Reference: [`DateTimePicker` and `DatePicker`](../forms/date-time-picker.md)
- Reference: [`TextColumn`](../tables/text-column.md)
- How-to: [Export records](../resources/exports.md)
