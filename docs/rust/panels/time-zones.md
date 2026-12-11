---
title: "Configure time zones and formatting"
description: Resolve IANA time zones and formatting locales for panel dates, amounts, inputs and application queries.
type: how-to
related:
  - panels/languages
  - forms/date-time-picker
  - tables/text-column
  - resources/exports
  - widgets/charts
prerequisites:
  - panels
filament: Timezones
---

Show dates and amounts using the store team's chosen conventions. Read [localization](languages.md) first: message language, formatting locale and time zone are independent settings.

## Set the panel’s time zone

The default is UTC. Choose an IANA zone on the panel:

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

The zone applies to date columns and entries, date filters, exports and pickers without an override. An invalid fixed zone fails boot. The browser's own zone doesn't replace the panel setting.

## Respect a user preference

Return a stored zone with `timezone_with`:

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
    .timezone_with(|user: &User| user.timezone.clone())
# }
# fn main() {}
```

The callback takes `&User` and returns `Option<String>`. A guest, missing preference or invalid preference uses the fixed panel zone.

## Override one control or column

An individual picker can choose another zone:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;

use crate::models::Order;

# fn placed_at() -> DateTimePicker<Order, laravel::time::Timestamp> {
DateTimePicker::new(Order::placed_at).timezone("America/New_York").required()
# }
# fn main() {}
```

A displayed timestamp can also pin its zone:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::TextColumn;

use crate::models::Order;

# fn placed() -> TextColumn<Order, laravel::time::Timestamp> {
TextColumn::new(Order::placed_at).date_time().timezone("America/New_York")
# }
# fn main() {}
```

Timestamp values represent instants; changing the display zone doesn't change those instants. Date-only and time-only values don't acquire a date or zone merely through formatting. [Date and time fields](../forms/date-time-picker.md) explains their input types.

## Read the zone in application code

Use the request's zone when formatting a timestamp in application code:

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

The formatter reads `halogen::i18n::timezone()` and presents the timestamp in that zone. Outside a panel request the helper returns UTC. This Rust formatter uses English weekday and month names; translating the panel does not translate that output. For daily reports, use local calendar boundaries before querying the corresponding instants.

## Use the shared formatting helpers

Custom components read the panel's formatting context rather than the browser's defaults. Their hooks and formatting calls belong in [the shared frontend reference](../../shared/javascript-react.md); the server supplies the resolved locale and zone in shared props.

## Choose a number and date locale [#write-numbers-in-the-readers-locale]

A fixed formatting locale or per-request resolver can differ from the interface language:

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
        .formatting_locale_with(|_request: &laravel::http::Request, user: Option<&User>| {
            user.and_then(|user| user.locale.clone())
        })
}
# fn main() {}
```

`formatting_locale_with` takes the request and optional user. An absent or invalid result falls back to the fixed formatting locale, then the request's language. Invalid fixed BCP 47 tags fail boot. Server code reads `halogen::i18n::formatting_locale()`.

Numeric text inputs parse the same conventions:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};

use crate::models::Order;

fn form(form: Form<Order>) -> Form<Order> {
    form.components((TextInput::new(Order::total).money("USD").required(),))
}
# fn main() {}
```

Columns, entries, stats and charts can pin their own locale. Keep data numeric and let formatting supply separators and currency placement.


## See also

- Reference: [Date and time fields](../forms/date-time-picker.md)
- How-to: [Filter dates](../tables/date-filter.md)
- Testing: [Test tables](../testing/tables.md)
