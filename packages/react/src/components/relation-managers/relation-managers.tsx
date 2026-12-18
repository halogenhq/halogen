import {
    colorClass,
    type NavigationBadge,
    type RelationManagerTab,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useId, useState, type ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { managerProp } from '@/components/relation-managers/manager-prop';
import { Suspense } from '@/components/suspense';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useQueryKey } from '@/hooks/use-query-key';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';
import { WhenShown } from '@/components/when-shown';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const RelationManagerTable = lazyExport(chunks.relationManager, 'RelationManagerTable');

// The query string key that names the open manager's tab, whose table the server sends with the page.
const RELATION = 'relation';

// The tab of the record's own form or infolist, when the managers' tabs follow it.
const CONTENT = '';

// They stand in for a table while it loads.
const SKELETON_ROWS = 3;

type Props = {
    tabs: RelationManagerTab[];
    // The managers' endpoints are under the owner record's URL.
    resource: Resource;
    record: ResourceRecord;
    // As on the View page.
    readOnly?: boolean;
    // The record's own form or infolist, as the first tab.
    content?: { label: string; children: ReactNode };
};

// A manager's table loads when it first shows, and one in a tab that the user opens at once, wherever the page is
// scrolled: a short tab that replaces a long one at the bottom of the page shortens it, which can leave the tab's panel
// below the fold.
export function RelationManagers({ tabs, resource, record, readOnly = false, content }: Props) {
    const t = useTranslator();
    const badges = usePage().props.relationManagerBadges as Record<string, NavigationBadge> | null | undefined;
    const keys = [...(content ? [CONTENT] : []), ...tabs.map((tab) => tab.name)];
    const [open, setOpen, landed] = useQueryKey(RELATION, keys);
    // Whether the user has opened a tab, whose managers then load at once.
    const [opened, setOpened] = useState(false);
    const [row, setRow] = useState<HTMLDivElement | null>(null);
    useSelectedTabInView(row, open);
    // A reload sent before the tab's URL lands carries the URL it was sent from, which Inertia then puts back.
    const wait = open !== landed;
    const manager = (tab: RelationManagerTab, heading?: boolean, eager = false) => (
        <ManagerSection
            key={tab.name}
            tab={tab}
            badge={badges?.[tab.name]}
            heading={heading}
            eager={eager}
            wait={wait}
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
                {/* The selected tab's bar hangs under it, which the scrolling list keeps room for rather than clip. */}
                <TabsList
                    ref={setRow}
                    variant="line"
                    data-halogen-tabs=""
                    className="tab-row max-w-full justify-start overflow-x-auto pb-1.5 group-data-horizontal/tabs:h-auto"
                >
                    {content && (
                        <TabsTrigger
                            value={CONTENT}
                            data-halogen-tab={CONTENT}
                            data-halogen-state={open === CONTENT ? 'active' : 'inactive'}
                        >
                            {content.label}
                        </TabsTrigger>
                    )}
                    {tabs.map((tab) => (
                        <TabsTrigger
                            key={tab.name}
                            value={tab.name}
                            data-halogen-tab={tab.name}
                            data-halogen-state={open === tab.name ? 'active' : 'inactive'}
                        >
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
                    <TabsContent key={tab.name} value={tab.name} className="flex min-w-0 flex-col gap-region pt-2">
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
    // Shows the manager under its own heading, rather than under its tab's.
    heading?: boolean;
    // Loads the table as it mounts, rather than once it shows.
    eager?: boolean;
    // While the open tab's URL is still being written.
    wait: boolean;
    resource: Resource;
    record: ResourceRecord;
    readOnly: boolean;
};

function ManagerSection({ tab, badge, heading, eager = false, wait, resource, record, readOnly }: SectionProps) {
    const id = useId();
    const title = heading && (
        <h2 id={id} className="flex items-center gap-2 text-section-title">
            {tab.icon && <Icon name={tab.icon} className="size-4 text-muted-foreground" />}
            {tab.label}
            {badge && <TabBadge badge={badge} />}
        </h2>
    );
    const loading = (
        <div className="flex flex-col gap-3">
            {title}
            <TableSkeleton label={tab.label} />
        </div>
    );
    const table = (
        <WhenShown prop={managerProp(tab.name)} eager={eager && !wait} wait={wait} fallback={loading}>
            <Suspense fallback={loading}>
                <RelationManagerTable
                    name={tab.name}
                    owner={resource}
                    record={record}
                    readOnly={readOnly}
                    heading={title || undefined}
                />
            </Suspense>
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

// Says what the badge counts for assistive technology.
function TabBadge({ badge }: { badge: NavigationBadge }) {
    return (
        <span
            data-halogen-badge=""
            data-halogen-color={badge.color ?? undefined}
            className={cn('status-badge', colorClass(badge.color ?? 'gray', 'subtle'))}
            title={badge.tooltip ?? undefined}
        >
            {badge.label}
            {badge.tooltip && <span className="sr-only"> {badge.tooltip}</span>}
        </span>
    );
}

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
