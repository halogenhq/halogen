import type { SelectChoice } from '@halogenhq/core/choices';

export type SingleProps = { choice: SelectChoice; value: string | null };
export type SingleEmits = { change: [key: string | null]; blur: [] };

export type ListProps = { choice: SelectChoice; value: string[] };
export type ListEmits = { change: [keys: string[]]; blur: [] };
