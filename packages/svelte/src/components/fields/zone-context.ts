import type { Current } from '@/lib/use-snapshot.svelte';

// The zone that a grid says once for its date and time inputs, under the ID that describes them.
export const ZONE_CONTEXT = Symbol('halogen-zone');

export type SharedZone = Current<{ id: string; timezone: string | null } | null>;
