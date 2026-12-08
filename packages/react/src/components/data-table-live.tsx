import { router } from '@inertiajs/react';
import { RefreshCwIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import { RECORDS_CHANGED, type RecordsChanged } from '@/lib/realtime';

type Props = {
    /** The slug of the list's resource, whose changes it counts. */
    resource: string;
    /** Whether a change reloads the list at once, rather than waiting for the user. */
    auto: boolean;
    /** The props that the refresh reloads, and those of them that it replaces rather than joins. */
    only: string[];
    reset?: string[];
};

/**
 * The refresh of a list whose records change in other browsers (D28). Unless the table refreshes on its own, it holds
 * back the reload that each change would make, which would move the rows under the user, and offers it in a pill that
 * counts the records changed, "3 updated · Refresh". A list that scrolls infinitely, whose rows Inertia can't reload
 * live since it merges them, reloads them from its first page, at once for a table that refreshes on its own. A visit
 * that reloads the records, the pill's or the user's own, shows every change so far.
 */
export function DataTableLive({ resource, auto, only, reset }: Props) {
    const t = useTranslator();
    const [changed, setChanged] = useState<ReadonlySet<string>>(() => new Set());
    useEffect(() => {
        if (auto && !reset) return;
        return router.on('live', ({ detail }) => {
            const change = detail.payload as Partial<RecordsChanged>;
            if (detail.event !== RECORDS_CHANGED || change.resource !== resource) return;
            if (auto) router.reload({ only, reset });
            else setChanged((current) => new Set(current).add(String(change.key)));
            return false;
        });
    }, [auto, resource, reset]);
    useEffect(
        () =>
            router.on('finish', ({ detail: { visit } }) => {
                if (visit.completed && (visit.only.length === 0 || visit.only.includes('records')))
                    setChanged(new Set());
            }),
        [],
    );
    if (changed.size === 0) return null;
    return (
        <Button variant="outline" size="sm" onClick={() => router.reload({ only, reset })}>
            <RefreshCwIcon aria-hidden="true" />
            {t('table.live.updated', { count: changed.size })} · {t('table.live.refresh')}
        </Button>
    );
}
