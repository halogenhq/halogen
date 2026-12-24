import type { Filter, FilterValue } from '@halogenhq/core';
import { createFilterLabels, type FilterLabels } from '@halogenhq/core/filters';
import { useTranslator } from '@/lib/i18n';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

type Options = { filters: Filter[]; values: Record<string, FilterValue>; optionsUrl: string };

// The labels of the filters' values, which core's `createFilterLabels` reads.
export function useFilterLabels(options: () => Options): Current<FilterLabels> {
    const t = useTranslator();
    const session = useSession(createFilterLabels, () => ({ ...options(), t }));
    return useSnapshot(session, (labels) => labels);
}
