import type { RecordView } from '@halogenhq/core';
import type { Snippet } from 'svelte';

// The record's page holds every entry in a card, and a modal holds them itself.
export type RecordViewProps = RecordView & { fillsPage?: boolean; after?: Snippet };
