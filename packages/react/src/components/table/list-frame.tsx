import type { Resource, SavedViews, TableLayout } from '@halogenhq/core';
import { createContext, use, type ComponentProps, type ReactNode, type Ref } from 'react';
import { createPortal } from 'react-dom';
import { RenderHook } from '@/components/render-hook';
import { Suspense } from '@/components/suspense';
import { CountsSlotContext, TabCountsContext } from '@/components/table/late-props';
import { Card } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent } from '@/components/ui/tabs';
import { useSlot } from '@/hooks/use-slot';
import { useSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// A list's tabs load with the first list that has them.
const DataTableTabs = lazyExport(() => import('@/components/table/data-table-tabs'), 'DataTableTabs');
// A page whose chart stands beside the tabs' counts loads them with it.
const TabCounts = lazyExport(() => import('@/components/table/tab-counts'), 'TabCounts');
const CountedPhoneTabs = lazyExport(() => import('@/components/table/tab-counts'), 'CountedPhoneTabs');
// The saved views' code, which lays the columns out as the user's default view does, loads with a list that keeps them.
const SavedViewLayout = lazyExport(() => import('@/components/table/saved-views-menu'), 'SavedViewLayout');

const LEVELS = ['h2', 'h3', 'h4', 'h5', 'h6'] as const;

export type HeadingLevel = (typeof LEVELS)[number];

export function levelUnder(level: HeadingLevel): HeadingLevel {
    return LEVELS[LEVELS.indexOf(level) + 1] ?? 'h6';
}

// Whether the list lies on a card of its own, whose edges and padding its parts keep to. A table inside a card, as a
// widget's or a select's, lies on that one.
export const ListCardContext = createContext(false);

type Props = {
    ref: Ref<HTMLDivElement>;
    resource: Resource;
    embedded: boolean;
    // Whether the list lies on a card of its own.
    isCard: boolean;
    // A phone's window, where the tabs that the page counts stand with their counts alone.
    // On a card that another part draws.
    isFlush?: boolean;
    narrow: boolean;
    headingLevel?: HeadingLevel;
    // At the end of the heading's line in an embedded card.
    headingEnd?: ReactNode;
    savedViews: SavedViews | null | undefined;
    url: string;
    onLayout: (layout: TableLayout) => void;
    // The saved views' menu, at the end of the tabs' row.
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
    isCard,
    isFlush,
    narrow,
    headingLevel: Heading = 'h2',
    headingEnd,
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
    const none = useSlot();
    const place = useSnapshot(use(CountsSlotContext) ?? none, (element) => element);
    const counted = { tabs, countLimit: resource.table.countLimit, label: resource.navigationLabel };
    // A sidebar of filters sits before or after the list where its region holds both, and behind the Filters button in
    // a narrower one.
    // The list's parts draw a line above them. A pixel up, the first line falls on the card's edge or on the tabs' line.
    const list = (
        <div className={cn('flex min-w-0 flex-col', isCard ? '-mt-px' : 'gap-4', sidebar && '@4xl/list:flex-row')}>
            {sidebar && (
                <aside
                    aria-label={t('table.filters.label')}
                    className={cn(
                        'hidden w-80 shrink-0 @4xl/list:block',
                        isCard && 'border-e p-4',
                        sidebar.side === 'end' && cn('order-last', isCard && 'border-s border-e-0'),
                    )}
                >
                    {/* The padding holds the focus rings, which the scroll would cut. */}
                    <div className="sticky top-[calc(var(--sticky-offset)+--spacing(3))] -m-1 max-h-[calc(100dvh-var(--sticky-offset)-var(--sticky-offset-bottom)-(--spacing(4)))] overflow-y-auto p-1">
                        {sidebar.content}
                    </div>
                </aside>
            )}
            <div className={cn('flex min-w-0 flex-1 flex-col', !isCard && 'gap-4')}>{children}</div>
        </div>
    );
    // It cuts its corners without a scroll of its own, which would hold what sticks to the window.
    const onCard = (content: ReactNode) =>
        isFlush ? (
            <ListCardContext value>{content}</ListCardContext>
        ) : isCard ? (
            <Card data-halogen-card="" className="gap-0 overflow-clip py-0">
                <ListCardContext value>{content}</ListCardContext>
            </Card>
        ) : (
            content
        );
    const described = resource.table.description && (
        <p className="text-sm text-muted-foreground">{resource.table.description}</p>
    );
    // An embedded card's heading is in it, of a widget's size, on the line of its tabs where it has the room.
    const headsCard = embedded && isCard;
    return (
        <div
            ref={ref}
            data-halogen-table=""
            className={cn('@container/list flex min-w-0 flex-col', !isFlush && 'gap-4')}
        >
            {savedViews && (
                <Suspense>
                    <SavedViewLayout views={savedViews} url={url} onLayout={onLayout} />
                </Suspense>
            )}
            {(heading || described) && !headsCard && (
                <div className="flex flex-col gap-1">
                    {heading && <Heading className="text-base font-medium">{heading}</Heading>}
                    {described}
                </div>
            )}
            {!embedded && <RenderHook hook="listRecordsTabsStart" />}
            {onCard(
                tabs.length > 0 && tab !== undefined ? (
                    // The tabs' list loads beside the panel, never
                    // around it, so that the list stays mounted as it does.
                    <Tabs
                        value={tab}
                        onValueChange={(name) => name !== null && onTab(name)}
                        className={isCard ? 'gap-0' : 'gap-4'}
                    >
                        {place &&
                            createPortal(
                                <Suspense fallback={null}>
                                    {narrow ? (
                                        <CountedPhoneTabs {...counted} />
                                    ) : (
                                        <TabCounts {...counted} active={tab} onTab={onTab} />
                                    )}
                                </Suspense>,
                                place,
                            )}
                        {!(narrow && place) && (
                            <div
                                className={cn(
                                    'flex min-w-0 items-center gap-x-6',
                                    isCard && 'border-b px-4',
                                    headsCard && 'flex-wrap @2xl/list:flex-nowrap',
                                )}
                            >
                                {headsCard && (heading || described) && (
                                    <div
                                        className={cn(
                                            'flex shrink-0 flex-col gap-0.5 pt-4 @2xl/list:py-3.5',
                                            headingEnd ? '@max-2xl/list:flex-1' : '@max-2xl/list:basis-full',
                                        )}
                                    >
                                        {heading && <Heading className="text-sm font-medium">{heading}</Heading>}
                                        {described}
                                    </div>
                                )}
                                <div
                                    className={cn(
                                        'min-w-0 flex-1 self-end',
                                        headingEnd &&
                                            (heading || described) &&
                                            '@max-2xl/list:order-1 @max-2xl/list:mt-1 @max-2xl/list:basis-full',
                                    )}
                                >
                                    <Suspense
                                        fallback={
                                            <div className="flex h-12 items-center">
                                                <Skeleton aria-hidden="true" className="h-6 w-64 max-w-full" />
                                            </div>
                                        }
                                    >
                                        <CountedTabs {...counted} active={tab} withoutCounts={!!place} />
                                    </Suspense>
                                </div>
                                {headsCard && headingEnd && (
                                    <div className="shrink-0 @max-2xl/list:self-start @max-2xl/list:pt-4">
                                        {headingEnd}
                                    </div>
                                )}
                                {viewsMenu}
                            </div>
                        )}
                        {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
                        <TabsContent value={tab} className="flex flex-col">
                            {list}
                        </TabsContent>
                    </Tabs>
                ) : (
                    <>
                        {/* The toolbar follows at once where it shows, and the rows otherwise. */}
                        {headsCard && (heading || described || headingEnd) && (
                            <div className="flex items-baseline gap-4 p-4 [&+*_[data-slot=list-card-band]:first-child]:pt-0">
                                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                    {heading && <Heading className="text-sm font-medium">{heading}</Heading>}
                                    {described}
                                </div>
                                {headingEnd}
                            </div>
                        )}
                        {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
                        {list}
                    </>
                ),
            )}
            {modals}
        </div>
    );
}

function CountedTabs({
    withoutCounts,
    ...props
}: Omit<ComponentProps<typeof DataTableTabs>, 'counts'> & { withoutCounts: boolean }) {
    const counts = use(TabCountsContext);
    return <DataTableTabs {...props} counts={withoutCounts ? undefined : (counts ?? undefined)} />;
}

// A band of the list's card: its toolbar, or what stands between that and the rows. One that shows nothing takes no room,
// at a width of the list's where its only part hides either.
export function ListCardBand({ children }: { children: ReactNode }) {
    if (!use(ListCardContext)) return children;
    return (
        <div
            data-slot="list-card-band"
            className="flex min-w-0 flex-col gap-3 px-4 py-3 not-has-[>*:not(.hidden)]:hidden @max-3xl/list:not-has-[>*:not(.hidden,[data-shown-from='3xl'])]:hidden @3xl/list:not-has-[>*:not(.hidden,[data-hidden-from='3xl'])]:hidden @4xl/list:not-has-[>*:not(.hidden,[data-hidden-from])]:hidden"
        >
            {children}
        </div>
    );
}
