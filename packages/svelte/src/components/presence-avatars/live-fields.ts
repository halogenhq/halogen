import type { LiveFields } from '@halogenhq/core/realtime';
import { getContext } from 'svelte';

export const LIVE_FIELDS = Symbol('halogen-live-fields');

// None outside a live record form.
export function useLiveFields(): LiveFields | undefined {
    return getContext(LIVE_FIELDS);
}
