import type { LiveFields } from '@halogenhq/core/realtime';
import { inject, type InjectionKey } from 'vue';

export const LIVE_FIELDS: InjectionKey<LiveFields> = Symbol('live-fields');

// None outside a live record form.
export function useLiveFields(): LiveFields | null {
    return inject(LIVE_FIELDS, null);
}
