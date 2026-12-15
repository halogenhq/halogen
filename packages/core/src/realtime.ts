import type { BroadcastEvent } from './contract.gen';

// The names that the panel's broadcasts and the browsers' client events arrive under, each one of the contract's
// `BroadcastEvent`s.

// A write of a resource's records, with a `RecordsChanged`.
export const RECORDS_CHANGED = 'RecordsChanged' satisfies BroadcastEvent;

// A `Notification`, on the user's own channel.
export const NOTIFICATION = 'halogen.notification' satisfies BroadcastEvent;

// An update of a collaborative field, with a `CollaborationUpdated`, on the field's channel.
export const COLLABORATION_UPDATED = 'halogen.collaboration' satisfies BroadcastEvent;

// The field that a user is in, a `FieldFocus`, on the record's presence channel.
export const FIELD_FOCUS = 'client-focus' satisfies BroadcastEvent;

// A collaborative field's carets, a `CaretAwareness`.
export const CARET_AWARENESS = 'client-awareness' satisfies BroadcastEvent;
