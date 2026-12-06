import { isWriting, type RelationManagerTab, type Resource, type ResourceRecord } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { RelationManagerTable, managerProp } from '@/components/relation-managers/relation-manager-table';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useQueryKey } from '@/hooks/use-query-key';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

/** The query string key that names the open manager's tab, whose table the server sends with the page. */
const RELATION = 'relation';

/** The skeleton rows that stand in for a table while it loads. */
const SKELETON_ROWS = 3;

type Props = {
    tabs: RelationManagerTab[];
    /** The owner record's resource and record, under whose URL the managers' endpoints are. */
    resource: Resource;
    record: ResourceRecord;
    /** Whether the managers only show their records, as on the View page. */
    readOnly?: boolean;
};

/**
 * The record's relation managers, under its form: a tab for each, as the form's tabs are, of which the URL's
 * `relation` names the open one. A tab's table loads when the tab first shows (D33), asking for its prop alone, with
 * skeleton rows in its place meanwhile. A link to the page that names a tab gets that tab's table
 * with the page.
 */
export function RelationManagers({ tabs, resource, record, readOnly = false }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useQueryKey(
        RELATION,
        tabs.map((tab) => tab.name),
    );

    return (
        <section aria-label={t('relation_managers.label')} className="min-w-0">
            <Tabs value={open} onValueChange={(value) => value !== null && setOpen(value)}>
                <TabsList className="max-w-full justify-start overflow-x-auto">
                    {tabs.map((tab) => (
                        <TabsTrigger key={tab.name} value={tab.name}>
                            {tab.icon && <Icon name={tab.icon} />}
                            {tab.label}
                        </TabsTrigger>
                    ))}
                </TabsList>
                {tabs.map((tab) => (
                    <TabsContent key={tab.name} value={tab.name} className="min-w-0 pt-2">
                        <WhenShown prop={managerProp(tab.name)} fallback={<TableSkeleton label={tab.label} />}>
                            <RelationManagerTable
                                name={tab.name}
                                owner={resource}
                                record={record}
                                readOnly={readOnly}
                            />
                        </WhenShown>
                    </TabsContent>
                ))}
            </Tabs>
        </section>
    );
}

/**
 * `children` once the page has `prop`, and `fallback` until then, which asks for `prop` alone when it shows. Inertia's
 * `<WhenVisible>` does the same, but asks even while a save is in flight, whose flashed toast the two requests then
 * race for (see `isWriting`); this waits for the save to finish.
 */
function WhenShown({ prop, fallback, children }: { prop: string; fallback: ReactNode; children: ReactNode }) {
    const loaded = usePage().props[prop] !== undefined;
    const writing = useIsWriting();
    const ref = useRef<HTMLDivElement>(null);
    const [shown, setShown] = useState(false);
    const fetching = useRef(false);

    useEffect(() => {
        if (loaded || !ref.current) return;
        const observer = new IntersectionObserver(([entry]) => setShown(entry.isIntersecting));
        observer.observe(ref.current);
        return () => observer.disconnect();
    }, [loaded]);

    useEffect(() => {
        if (loaded || !shown || writing || isWriting() || fetching.current) return;
        fetching.current = true;
        router.reload({ only: [prop], preserveErrors: true, onFinish: () => (fetching.current = false) });
    }, [loaded, shown, writing, prop]);

    return loaded ? children : <div ref={ref}>{fallback}</div>;
}

/** Placeholders in the place of a manager's table, until it loads. */
function TableSkeleton({ label }: { label: string }) {
    const t = useTranslator();
    return (
        <div className="flex flex-col gap-3 rounded-lg border p-4" aria-busy>
            <span className="sr-only">{t('table.loading', { label })}</span>
            {Array.from({ length: SKELETON_ROWS }, (_, row) => (
                <Skeleton key={row} aria-hidden className="h-6 w-full" />
            ))}
        </div>
    );
}
