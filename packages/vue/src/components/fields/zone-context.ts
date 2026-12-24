import type { ComputedRef, InjectionKey } from 'vue';

// The zone that a grid says once for its date and time inputs, under the ID that describes them.
export const ZONE_CONTEXT: InjectionKey<ComputedRef<{ id: string; timezone: string | null } | null>> =
    Symbol('halogen-zone');
