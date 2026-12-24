import type { PresenceMember } from '@halogenhq/core';
import { getContext } from 'svelte';

// What a live record form tells each field's heading, by the control's `id`. `review` opens the choice between the
// user's value and the one that another user saved. The collaborative fields' documents sync under the record's URL and
// presence channel.
export type LiveFields = {
    focusedOn: (id: string) => PresenceMember[];
    conflictOf: (id: string) => { by?: PresenceMember } | undefined;
    review: () => void;
    record: { url: string; presence: string };
};

export const LIVE_FIELDS = Symbol('halogen-live-fields');

// None outside a live record form.
export function useLiveFields(): LiveFields | undefined {
    return getContext(LIVE_FIELDS);
}
