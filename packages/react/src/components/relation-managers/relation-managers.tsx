import {
    isWriting,
    type NavigationBadge,
    type RelationManagerTab,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { badgeColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { RelationManagerTable, managerProp } from '@/components/relation-managers/relation-manager-table';
import { Badge } from '@/components/ui/badge';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useQueryKey } from '@/hooks/use-query-key';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

/** The query string key that names the open manager's tab, whose table the server sends with the page. */
const RELATION = 'relation';

/** The key of the tab of the record's own form or infolist, when the managers' tabs follow it. */
const CONTENT = '';

/** The skeleton rows that stand in for a table while it loads. */
const SKELETON_ROWS = 3;

type Props = {
    tabs: RelationManagerTab[];
    /** The owner record's resource and record, under whose URL the managers' endpoints are. */
    resource: Resource;
    record: ResourceRecord;
    /** Whether the managers only show their records, as on the View page. */
    readOnly?: boolean;
    /** The record's own form or infolist, as the first tab, with its label, when the managers' tabs follow it. */
    content?: { label: string; children: ReactNode };
};

/**
 * The record's relation managers, under its form: a tab for each manager or group of managers, as the form's tabs
 * are, of which the URL's `relation` names the open one, with the badges that load after the page. A manager's table
 * loads when it first shows (D33), asking for its prop alone, with skeleton rows in its place meanwhile. A tab that the
 * user opens loads its tables at once, wherever the page is scrolled, as a link to the page that names the tab gets
 * them with the page: a short tab that replaces a long one at the bottom of the page shortens it, which can leave the
 * tab's panel below the fold. A group's tab holds its managers one under the other, each under its heading, and a page
 * with a single manager shows it as a section under its heading. With `content`, the record's own form or infolist is
 * the first tab.
 */
export function RelationManagers({ tabs, resource, record, readOnly = false, content }: Props) {
    const t = useTranslator();
    const badges = usePage().props.relationManagerBadges as Record<string, NavigationBadge> | null | undefined;
    const keys = [...(content ? [CONTENT] : []), ...tabs.map((tab) => tab.name)];
    const [open, setOpen] = useQueryKey(RELATION, keys);
    // Whether the user has opened a tab, whose managers then load at once.
    const [opened, setOpened] = useState(false);
    const manager = (tab: RelationManagerTab, heading?: boolean, eager = false) => (
        <ManagerSection
            key={tab.name}
            tab={tab}
            badge={badges?.[tab.name]}
            heading={heading}
            eager={eager}
            resource={resource}
            record={record}
            readOnly={readOnly}
        />
    );

    if (!content && tabs.length === 1 && !tabs[0].managers?.length) return manager(tabs[0], true);

    return (
        <section aria-label={t('relation_managers.label')} className="min-w-0">
            <Tabs
                value={open}
                onValueChange={(value) => {
                    if (value === null) return;
                    setOpened(true);
                    setOpen(value);
                }}
            >
                <TabsList className="max-w-full justify-start overflow-x-auto">
                    {content && <TabsTrigger value={CONTENT}>{content.label}</TabsTrigger>}
                    {tabs.map((tab) => (
                        <TabsTrigger key={tab.name} value={tab.name}>
                            {tab.icon && <Icon name={tab.icon} />}
                            {tab.label}
                            {badges?.[tab.name] && <TabBadge badge={badges[tab.name]} />}
                        </TabsTrigger>
                    ))}
                </TabsList>
                {content && (
                    <TabsContent value={CONTENT} className="min-w-0 pt-2">
                        {content.children}
                    </TabsContent>
                )}
                {tabs.map((tab) => (
                    <TabsContent key={tab.name} value={tab.name} className="flex min-w-0 flex-col gap-8 pt-2">
                        {tab.managers?.length
                            ? tab.managers.map((member) => manager(member, true, opened && open === tab.name))
                            : manager(tab, false, opened && open === tab.name)}
                    </TabsContent>
                ))}
            </Tabs>
        </section>
    );
}

type SectionProps = {
    tab: RelationManagerTab;
    badge?: NavigationBadge;
    /** Whether the manager shows under its own heading, rather than under its tab's. */
    heading?: boolean;
    /** Whether the table loads as it mounts, in a tab that the user opened, rather than once it shows. */
    eager?: boolean;
    resource: Resource;
    record: ResourceRecord;
    readOnly: boolean;
};

/** One manager's table, under its heading when it has one, which loads when it first shows. */
function ManagerSection({ tab, badge, heading, eager = false, resource, record, readOnly }: SectionProps) {
    const id = useId();
    const title = heading && (
        <h2 id={id} className="flex items-center gap-2 text-base font-semibold">
            {tab.icon && <Icon name={tab.icon} className="size-4 text-muted-foreground" />}
            {tab.label}
            {badge && <TabBadge badge={badge} />}
        </h2>
    );
    const table = (
        <WhenShown
            prop={managerProp(tab.name)}
            eager={eager}
            fallback={
                <div className="flex flex-col gap-3">
                    {title}
                    <TableSkeleton label={tab.label} />
                </div>
            }
        >
            <RelationManagerTable
                name={tab.name}
                owner={resource}
                record={record}
                readOnly={readOnly}
                heading={title || undefined}
            />
        </WhenShown>
    );
    return heading ? (
        <section aria-labelledby={id} className="min-w-0">
            {table}
        </section>
    ) : (
        table
    );
}

/** A tab's or a heading's badge, in its color, with what it counts for assistive technology. */
function TabBadge({ badge }: { badge: NavigationBadge }) {
    return (
        <Badge
            variant="secondary"
            className={cn('tabular-nums', badge.color && badgeColor(badge.color))}
            title={badge.tooltip ?? undefined}
        >
            {badge.label}
            {badge.tooltip && <span className="sr-only"> {badge.tooltip}</span>}
        </Badge>
    );
}

type WhenShownProps = { prop: string; eager: boolean; fallback: ReactNode; children: ReactNode };

/**
 * `children` once the page has `prop`, and `fallback` until then, which asks for `prop` alone when it shows, or at once
 * when `eager`. Inertia's `<WhenVisible>` does the same, but asks even while a save is in flight, whose flashed toast
 * the two requests then race for (see `isWriting`); this waits for the save to finish.
 */
function WhenShown({ prop, eager, fallback, children }: WhenShownProps) {
    const loaded = usePage().props[prop] !== undefined;
    const writing = useIsWriting();
    const ref = useRef<HTMLDivElement>(null);
    const [shown, setShown] = useState(false);
    const fetching = useRef(false);

    useEffect(() => {
        if (loaded || eager || !ref.current) return;
        const observer = new IntersectionObserver(([entry]) => setShown(entry.isIntersecting));
        observer.observe(ref.current);
        return () => observer.disconnect();
    }, [loaded, eager]);

    useEffect(() => {
        if (loaded || !(shown || eager) || writing || isWriting() || fetching.current) return;
        fetching.current = true;
        router.reload({ only: [prop], preserveErrors: true, onFinish: () => (fetching.current = false) });
    }, [loaded, shown, eager, writing, prop]);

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
