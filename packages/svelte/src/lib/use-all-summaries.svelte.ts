import type { ColumnSummaries, TableQuery } from '@halogenhq/core';
import { createAllSummaries } from '@halogenhq/core/table';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

type Options = { values: ColumnSummaries | null | undefined; query: TableQuery };

// The summaries of every record that the list matches, or `undefined` while they are on their way, which core's
// `createAllSummaries` asks for.
export function useAllSummaries(options: () => Options): Current<ColumnSummaries | null | undefined> {
    const session = useSession(createAllSummaries, options);
    const snapshot = useSnapshot(session, (state) => state);
    const shown = $derived.by(() => {
        void snapshot.current;
        return session.shown(options());
    });
    return {
        get current() {
            return shown;
        },
    };
}
