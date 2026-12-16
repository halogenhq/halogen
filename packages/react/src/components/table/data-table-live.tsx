import { isWriting } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { RefreshCwIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { RECORDS_CHANGED, type RecordsChanged } from '@halogenhq/core';

// The least time between two reloads that changes make, as the server throttles the live props that Inertia reloads.
const THROTTLE = 2000;

type Props = {
    resource: string;
    // A change reloads the list, rather than waiting for the user.
    auto: boolean;
    only: string[];
    // The props of `only` that the refresh replaces rather than joins.
    reset?: string[];
};

// Unless the table refreshes on its own, a change's reload waits for the user, so the rows don't move under them, and
// the list reloads the page's other props that the change feeds itself, such as the navigation's badges.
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
            for (const prop of detail.props) if (!only.includes(prop)) others.add(prop);
            if (!auto) {
                // A host's event names no record, so each one counts.
                const keys = isWrite ? (change.keys ?? []).map(String) : [`${detail.event}#${++arrivals}`];
                setChanged((current) => new Set([...current, ...keys]));
                if (others.size === 0) return false;
            }
            timer ??= setTimeout(
                () => {
                    timer = undefined;
                    // A write in flight brings the page's other props itself.
                    const props = [...(auto ? only : []), ...(isWriting() ? [] : others)];
                    others.clear();
                    if (props.length === 0) return;
                    last = Date.now();
                    router.reload({ only: props, ...(auto && { reset }), preserveErrors: true });
                },
                Math.max(0, last + THROTTLE - Date.now()),
            );
            return false;
        });
        return () => {
            off();
            clearTimeout(timer);
        };
    }, [auto, resource, only, reset]);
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
        <Button
            variant="outline"
            className={cn('h-control', controlSurface)}
            onClick={() => router.reload({ only, reset })}
        >
            <RefreshCwIcon aria-hidden="true" />
            {t('table.live.updated', { count: changed.size })} · {t('table.live.refresh')}
        </Button>
    );
}
