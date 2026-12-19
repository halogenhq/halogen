import type { Filter, FilterValue } from '@halogenhq/core';
import { createFilterLabels, type FilterLabels } from '@halogenhq/core/filters';
import { useEffect, useLayoutEffect, useState } from 'react';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';

// The labels of the filters' values, which core's `createFilterLabels` reads.
export function useFilterLabels(
    filters: Filter[],
    values: Record<string, FilterValue>,
    optionsUrl: string,
): FilterLabels {
    const t = useTranslator();
    const options = { filters, values, optionsUrl, t };
    const [session] = useState(() => createFilterLabels(options));
    useLayoutEffect(() => session.setOptions(options));
    useEffect(() => session.start(), [session]);
    return useSnapshot(session, (labels) => labels);
}
