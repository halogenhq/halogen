import type { BroadcastEvent } from './contract.gen';

// The names that the panel's broadcasts and the browsers' client events arrive under, each one of the contract's
// `BroadcastEvent`s.

/** A write of a resource's records, with a `RecordsChanged`. */
export const RECORDS_CHANGED = 'RecordsChanged' satisfies BroadcastEvent;

/** A notification sent to the user with `Notification::broadcast`, on their own channel, with the `Notification`. */
export const NOTIFICATION = 'halogen.notification' satisfies BroadcastEvent;

/** An update that a collaborative field's sync route relays on the field's channel, with a `CollaborationUpdated`. */
export const COLLABORATION_UPDATED = 'halogen.collaboration' satisfies BroadcastEvent;

/** The client event that tells the others on a record's presence channel the field a user is in, a `FieldFocus`. */
export const FIELD_FOCUS = 'client-focus' satisfies BroadcastEvent;

/** The client event of a collaborative field's carets, a `CaretAwareness`. */
export const CARET_AWARENESS = 'client-awareness' satisfies BroadcastEvent;
