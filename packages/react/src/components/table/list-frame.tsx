import type { Resource, SavedViews, TableLayout } from '@halogenhq/core';
import { use, type ComponentProps, type ReactNode, type Ref } from 'react';
import { RenderHook } from '@/components/render-hook';
import { Suspense } from '@/components/suspense';
import { TabCountsContext } from '@/components/table/late-props';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent } from '@/components/ui/tabs';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// A list's tabs load with the first list that has them.
const DataTableTabs = lazyExport(() => import('@/components/table/data-table-tabs'), 'DataTableTabs');
// The saved views' code, which lays the columns out as the user's default view does, loads with a list that keeps them.
const SavedViewLayout = lazyExport(() => import('@/components/table/saved-views-menu'), 'SavedViewLayout');

const LEVELS = ['h2', 'h3', 'h4', 'h5', 'h6'] as const;

export type HeadingLevel = (typeof LEVELS)[number];

export function levelUnder(level: HeadingLevel): HeadingLevel {
    return LEVELS[LEVELS.indexOf(level) + 1] ?? 'h6';
}

type Props = {
    ref: Ref<HTMLDivElement>;
    resource: Resource;
    embedded: boolean;
    headingLevel?: HeadingLevel;
    savedViews: SavedViews | null | undefined;
    url: string;
    onLayout: (layout: TableLayout) => void;
    // The saved views' menu, at the start of the tabs' row.
    viewsMenu?: ReactNode;
    // The query's tab, or the table's default, or its first, and from a click on another, that one.
    tab: string | undefined;
    onTab: (name: string) => void;
    // A sidebar of filters, on its side of the list.
    sidebar: { side: 'start' | 'end'; content: ReactNode } | null;
    children: ReactNode;
    // The modals of the rows' actions and previews.
    modals: ReactNode;
};

// A list's region: its heading, its tabs and its filters' sidebar around it.
export function ListFrame({
    ref,
    resource,
    embedded,
    headingLevel: Heading = 'h2',
    savedViews,
    url,
    onLayout,
    viewsMenu,
    tab,
    onTab,
    sidebar,
    children,
    modals,
}: Props) {
    const t = useTranslator();
    const heading = resource.table.heading;
    const tabs = resource.table.tabs ?? [];
    // A sidebar of filters sits before or after the list where its region holds both, and behind the Filters button in
    // a narrower one.
    const list = (
        <div className={cn('flex min-w-0 flex-col gap-4', sidebar && '@4xl/list:flex-row @4xl/list:items-start')}>
            {sidebar && (
                <aside
                    aria-label={t('table.filters.label')}
                    className={cn(
                        'sticky top-[calc(var(--sticky-offset)+--spacing(3))] hidden w-80 shrink-0 @4xl/list:block',
                        sidebar.side === 'end' && 'order-last',
                    )}
                >
                    {/* The padding holds the focus rings, which the scroll would cut. */}
                    <div className="-m-1 max-h-[calc(100dvh-var(--sticky-offset)-var(--sticky-offset-bottom)-(--spacing(4)))] overflow-y-auto p-1">
                        {sidebar.content}
                    </div>
                </aside>
            )}
            <div className="flex min-w-0 flex-1 flex-col gap-4">{children}</div>
        </div>
    );
    return (
        <div ref={ref} data-halogen-table="" className="@container/list flex min-w-0 flex-col gap-4">
            {savedViews && (
                <Suspense>
                    <SavedViewLayout views={savedViews} url={url} onLayout={onLayout} />
                </Suspense>
            )}
            {(heading || resource.table.description) && (
                <div className="flex flex-col gap-1">
                    {heading && <Heading className="text-base font-medium">{heading}</Heading>}
                    {resource.table.description && (
                        <p className="text-sm text-muted-foreground">{resource.table.description}</p>
                    )}
                </div>
            )}
            {!embedded && <RenderHook hook="listRecordsTabsStart" />}
            {tabs.length > 0 && tab !== undefined ? (
                // The tabs' list loads beside the panel, never
                // around it, so that the list stays mounted as it does.
                <Tabs value={tab} onValueChange={(name) => name !== null && onTab(name)} className="gap-4">
                    <div className="flex min-w-0 items-center gap-3">
                        {viewsMenu}
                        <div className="min-w-0 flex-1">
                            <Suspense
                                fallback={
                                    <Skeleton
                                        aria-hidden="true"
                                        className="h-8 w-64 max-w-full pointer-coarse:h-12.75"
                                    />
                                }
                            >
                                <CountedTabs
                                    tabs={tabs}
                                    active={tab}
                                    countLimit={resource.table.countLimit}
                                    label={resource.navigationLabel}
                                />
                            </Suspense>
                        </div>
                    </div>
                    {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
                    <TabsContent value={tab} className="flex flex-col">
                        {list}
                    </TabsContent>
                </Tabs>
            ) : (
                <>
                    {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
                    {list}
                </>
            )}
            {modals}
        </div>
    );
}

function CountedTabs(props: Omit<ComponentProps<typeof DataTableTabs>, 'counts'>) {
    return <DataTableTabs {...props} counts={use(TabCountsContext) ?? undefined} />;
}
