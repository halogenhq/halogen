import type { ColumnSummaries, TableQuery } from '@halogenhq/core';
import { createAllSummaries } from '@halogenhq/core/table';
import { computed, watchEffect, type ComputedRef } from 'vue';
import { useSnapshot } from '@/lib/use-snapshot';
import { useWhileMounted } from '@/lib/use-while-mounted';

type Options = { values: ColumnSummaries | null | undefined; query: TableQuery };

// The summaries of every record that the list matches, or `undefined` while they are on their way, which core's
// `createAllSummaries` asks for.
export function useAllSummaries(options: () => Options): ComputedRef<ColumnSummaries | null | undefined> {
    const session = createAllSummaries(options());
    watchEffect(() => session.setOptions(options()));
    useWhileMounted(session.start);
    const snapshot = useSnapshot(session, (state) => state);
    return computed(() => {
        void snapshot.value;
        return session.shown(options());
    });
}
