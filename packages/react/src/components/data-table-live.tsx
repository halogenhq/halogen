import { isWriting } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { RefreshCwIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import { RECORDS_CHANGED, type RecordsChanged } from '@halogenhq/core';

/** How long the page's other props that a change feeds wait between two reloads, as the server throttles them. */
const THROTTLE = 2000;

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
 * The refresh of a list whose records change in other browsers (D28), or on an event of the host's that the table
 * follows, such as a reader's comment that the website saves. Unless the table refreshes on its own, it holds back the
 * reload that each change would make, which would move the rows under the user, and offers it in a pill that counts
 * the records changed, and each of the host's events as one, "3 updated · Refresh". A list that scrolls infinitely,
 * whose rows Inertia can't reload live since it merges them, reloads them from its first page, at once for a table
 * that refreshes on its own. A visit that reloads the records, the pill's or the user's own, shows every change so far.
 *
 * Holding back a change holds back the whole reload, so the list reloads the page's other props that the change feeds
 * itself, throttled, such as the navigation's badges and the list's widgets, which follow the change at once. A save in
 * flight, whose toast the reload would race for, skips them, since the page that the save lands on loads them again.
 */
export function DataTableLive({ resource, auto, only, reset }: Props) {
    const t = useTranslator();
    const [changed, setChanged] = useState<ReadonlySet<string>>(() => new Set());
    useEffect(() => {
        if (auto && !reset) return;
        let last = 0;
        let arrivals = 0;
        let timer: ReturnType<typeof setTimeout> | undefined;
        const others = new Set<string>();
        const off = router.on('live', ({ detail }) => {
            if (!detail.props.some((prop) => only.includes(prop))) return;
            const change = detail.payload as Partial<RecordsChanged>;
            const isWrite = detail.event === RECORDS_CHANGED;
            if (isWrite && change.resource !== resource) return;
            // A host's event names no record, so each one counts.
            const key = isWrite ? String(change.key) : `${detail.event}#${++arrivals}`;
            if (auto) router.reload({ only, reset });
            else setChanged((current) => new Set(current).add(key));
            for (const prop of detail.props) if (!only.includes(prop)) others.add(prop);
            if (others.size > 0 && !timer) {
                timer = setTimeout(
                    () => {
                        timer = undefined;
                        const props = [...others];
                        others.clear();
                        if (isWriting()) return;
                        last = Date.now();
                        router.reload({ only: props, preserveErrors: true });
                    },
                    Math.max(0, last + THROTTLE - Date.now()),
                );
            }
            return false;
        });
        return () => {
            off();
            clearTimeout(timer);
        };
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
