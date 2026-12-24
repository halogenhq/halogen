import type { Filter, FilterValue } from '@halogenhq/core';
import { createFilterLabels, type FilterLabels } from '@halogenhq/core/filters';
import { watchEffect, watchPostEffect, type ComputedRef } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { useSnapshot } from '@/lib/use-snapshot';

type Options = { filters: Filter[]; values: Record<string, FilterValue>; optionsUrl: string };

// The labels of the filters' values, which core's `createFilterLabels` reads.
export function useFilterLabels(options: () => Options): ComputedRef<FilterLabels> {
    const t = useTranslator();
    const all = () => ({ ...options(), t });
    const session = createFilterLabels(all());
    watchEffect(() => session.setOptions(all()));
    watchPostEffect((onCleanup) => onCleanup(session.start()));
    return useSnapshot(session, (labels) => labels);
}
