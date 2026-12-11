---
title: Realtime and collaboration
description: Keep shared records current across browsers, merge concurrent work, and store discussions, rich-text drafts and activity beside your records.
type: explanation
related:
  - realtime/set-up
  - realtime/live-data
  - realtime/presence
  - realtime/discussions
  - resources/activity-log
prerequisites:
  - concepts/writes
---

Realtime keeps the team's open pages connected to committed records. A broadcast identifies a change; each recipient reloads through their own scoped query and policies.

Choose between refreshing saved records and sharing a draft. Lists, widgets and forms follow saved data. Collaborative rich text shares typing inside a draft, while discussions store messages beside a record or page.

## Connected pages

Enable broadcasting on a panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
}
# fn main() {}
```

Configure Reverb and a queue worker using [Set up broadcasting](set-up.md). Lists and edit forms then subscribe to the relevant channels. Widgets declare their source models; table widgets and navigation badges follow their resources.

A broadcasting panel without a configured Reverb connection polls lists every 15 seconds. Explicit widget and table polling can cover data changed outside the panel. A configured socket disconnecting doesn't activate that fallback.

## Saved values and drafts

Lists collect changes behind a refresh pill unless automatic refresh is enabled. Edit forms merge saved values into untouched fields and preserve local edits. Conflicting fields require review before a save can safely replace them.

Collaborative rich text uses a persisted shared draft. A normal resource save still validates and authorizes the final field value. Discussions have their own messages, replies and access checks. Activity logging records committed operations independently of broadcasting.

## Why it works this way

Sending record values to every subscriber would require a separate projection for each recipient. Identifier-only notifications let the ordinary request path apply the reader's field visibility, scope and current access. The list's refresh pill also lets users control when rows move during selection.

Read [The life of a write](../concepts/writes.md) for the events that drive these updates.

## Guides

- [Set up broadcasting](set-up.md)
- [Keep lists, records and widgets live](live-data.md)
- [Show who else is editing](presence.md)
- [Write rich text together](collaborative-editing.md)
- [Discuss records and pages](discussions.md)

## Reference

- [Broadcast wire data](../../shared/broadcasts.md)

## See also

- How-to: [Keep an activity log](../resources/activity-log.md)
- How-to: [Run realtime in production](../deployment/realtime.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
