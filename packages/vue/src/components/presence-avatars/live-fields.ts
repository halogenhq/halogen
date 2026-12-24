import type { PresenceMember } from '@halogenhq/core';
import { inject, type InjectionKey } from 'vue';

// What a live record form tells each field's heading, by the control's `id`. `review` opens the choice between the
// user's value and the one that another user saved. The collaborative fields' documents sync under the record's URL and
// presence channel.
export type LiveFields = {
    focusedOn: (id: string) => PresenceMember[];
    conflictOf: (id: string) => { by?: PresenceMember } | undefined;
    review: () => void;
    record: { url: string; presence: string };
};

export const LIVE_FIELDS: InjectionKey<LiveFields> = Symbol('live-fields');

// None outside a live record form.
export function useLiveFields(): LiveFields | null {
    return inject(LIVE_FIELDS, null);
}
