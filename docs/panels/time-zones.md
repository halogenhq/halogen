---
title: Time zones and formatting
description: Show and read every date in the panel's time zone or each user's, and write numbers, money and dates in the reader's locale.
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
roadmap: [P35]
---

Show every date and time in the shop's time zone, or in each user's own, whatever the browser's clock says, and write numbers and money as the reader's locale writes them.

Before you start: read [Translate a panel](languages.md), since the request's locale also decides how numbers and dates are written.

## Set the panel's time zone

`timezone("America/New_York")` sets the zone that the panel shows and reads every date and time in, by its IANA name. Shop ships from New York, so its orders are placed and shipped on New York's clock:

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
- the hours and days of a chart's trend;
- the timestamps that exports write.

It is UTC unless set, the zone of Laravel for Rust's clock. A name that the zone database lacks fails the boot, with a message that starts ``the panel's time zone: `America/New_Yrok` isn't a time zone of the IANA database``.

## Give each user their own zone

`timezone_using(|user| ..)` gives each logged-in user a zone of their own. Shop keeps it in `User::timezone`, so a member of the team who works from Madrid reads the orders on Madrid's clock:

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

A user whose zone is `None`, or a name that the database lacks, gets the panel's zone, as guests do. The zone is a hidden context value of the request, so a queued export writes in the zone of the request that queued it.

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

Both panic as the panel is built when the zone isn't one of the database's, and when the column holds a calendar date or a wall time. A `civil::Date` column, such as a birthday, and a `civil::DateTime` column, a wall time, belong to no zone and read the same everywhere. [`DateTimePicker` and `DatePicker`](../forms/date-time-picker.md) and [`TextColumn`](../tables/text-column.md) list their other options.

## Read the zone in your code

`halogen::i18n::timezone()` gives your code the request's zone, or UTC outside a request. A widget or a custom page that sorts orders into days uses it, so its days match the panel's columns:

```rust,standalone_crate {title="src/admin/widgets/orders_by_day.rs"}
# use app::*;
use halogen::i18n::timezone;

use crate::models::Order;

/// The day the order was placed on, in the user's zone, as "Tuesday 9 December".
pub fn placed_on(order: &Order) -> String {
    order.placed_at.to_zoned_datetime(timezone()).strftime("%A %-d %B").to_string()
}
# fn main() {}
```

A React component of yours reads the zone with `useTimeZone()` from `@halogenhq/react`, and hands it to `formatDate` from `@halogenhq/core`, so a moment reads as it does in the panel's own columns:

```tsx {title="resources/js/components/placed-at.tsx"}
import { formatDate } from '@halogenhq/core';
import { useTimeZone } from '@halogenhq/react';

export function PlacedAt({ at }: { at: string }) {
    const timeZone = useTimeZone();
    return <time dateTime={at}>{formatDate('dateTime', at, { timeZone })?.text}</time>;
}
```

## Write numbers in the reader's locale

The request's locale is also its formatting locale, so a member of the team who reads Spanish sees a total of 2,500.50 dollars as "2500,50 US$", and one who reads English sees "$2,500.50". The columns, entries, stats, summaries and chart axes write their numbers, money and dates in it.

`formatting_locale` sets a locale for numbers and dates apart from the language, for a panel in English with Spanish numbers, and `formatting_locale_using` picks one per request, as `locale_using` picks the language:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen_react::React;
use laravel::http::Request;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .formatting_locale("en-US")
        .formatting_locale_using(|_request: &Request, user: Option<&User>| {
            user.and_then(|user| user.locale.clone())
        })
}
```

A malformed language tag fails the boot. One value can pin its own locale wherever it shows: `TextColumn::locale("es-ES")` on a column, and the same `locale` on an entry, a stat, a summary and a chart's axis.

A number field reads the locale's separators too. `TextInput::numeric()` and `TextInput::money("USD")` accept "2.500,50" from a reader of Spanish, and submit the number 2500.50, which the server validates as any other. Text that the locale can't read is an error on the field, never a zero:

```rust,ignore {title="src/admin/resources/orders.rs"}
TextInput::new(Order::total).money("USD").required().min_value(0.0)
```

A currency is an ISO 4217 code, as `money("USD")` takes it. Exports keep numbers and dates as values, not formatted text, so a spreadsheet shows them in its own locale.

## See also

- How-to: [Translate a panel](languages.md)
- Reference: [`DateTimePicker` and `DatePicker`](../forms/date-time-picker.md)
- Reference: [`TextColumn`](../tables/text-column.md)
- How-to: [Export records](../resources/exports.md)
