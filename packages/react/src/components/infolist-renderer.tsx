import {
    entrySpan,
    isBuiltin,
    isCustomEntry,
    isCustomLayout,
    isEntry,
    isLayout,
    isStaticContent,
    placement,
    shownComponents,
    unreachable,
    type Component,
    type BuiltinComponent,
    type ColumnSpan,
    type EntryStates,
    type Infolist,
    type LayoutComponent,
    type ResourceRecord,
    type ResponsiveCount,
} from '@halogenhq/core';
import { fallbackLocale } from '@halogenhq/core/content-locales';
import { flexColumn, flexItem } from '@halogenhq/core/form-layout';
import { gridColumns, gridItem, type PerSize } from '@halogenhq/core/grid';
import { listCount, mainColumn, pageCards } from '@halogenhq/core/page-cards';
import { isArticle } from '@halogenhq/core/value-look';
import { WhenVisible } from '@inertiajs/react';
import { use, useMemo, type CSSProperties, type ReactNode } from 'react';
import { EntryView, type RenderSuffixAction } from '@/components/entries/entry';
import { FileProps } from '@/components/files/file-refresh';
import { GridLayout } from '@/components/fields/grid';
import { UnknownComponent } from '@/components/host-component';
import { SectionLayout } from '@/components/fields/section';
import { CustomLayoutView } from '@/components/layouts/custom-layout';
import { FieldsetLayout } from '@/components/layouts/fieldset';
import { FlexLayout } from '@/components/layouts/flex';
import { StaticContentView } from '@/components/layouts/static-content';
import { TabsLayout } from '@/components/layouts/tabs';
import { SectionBody, SectionCard } from '@/components/patterns/section';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

type Props = {
    infolist: Infolist;
    // With the states of the entries outside lazy sections.
    record: ResourceRecord;
    // By the entry's name.
    entryUrls: Record<string, string>;
    // The states of each lazy section that has loaded, by the section's key.
    lazyEntries?: Record<string, EntryStates>;
    // Only a record's View page runs an entry's suffix action.
    renderSuffixAction?: RenderSuffixAction;
    // Only a record's View page runs a section's record actions.
    renderHeaderAction?: RenderSuffixAction;
    // A page's infolist shows its entries in cards: its sections are cards, and the entries between them sit in a card
    // of their own.
    fillsPage?: boolean;
    // What the record's page shows after the infolist, at the end of its main column when it has a side column.
    after?: ReactNode;
};

// A card's facts sit closer than its sections.
const FACTS = 'gap-x-3 gap-y-4';

type Context = {
    values: Record<string, unknown>;
    urls: Record<string, string>;
    lazyEntries: Record<string, EntryStates>;
    columns: PerSize<number>;
    renderSuffixAction?: RenderSuffixAction;
    renderHeaderAction?: RenderSuffixAction;
    // Inside a card, a section is drawn flat rather than as a card of its own.
    nested?: boolean;
    // Of a repeated item, such as `comments.0.`, which starts the ids of its entries.
    idPrefix?: string;
    after?: ReactNode;
};

// A lazy section asks for its entries' states as the prop `lazyEntries.<key>` once it scrolls into view.
export function InfolistRenderer({
    infolist,
    record,
    entryUrls,
    lazyEntries = {},
    renderSuffixAction,
    renderHeaderAction,
    fillsPage,
    after,
}: Props) {
    const columns = gridColumns(infolist.columns);
    const context: Context = {
        values: record,
        urls: entryUrls,
        lazyEntries,
        columns,
        renderSuffixAction,
        renderHeaderAction,
    };
    if (!fillsPage) {
        return (
            <GridLayout columns={columns}>
                <Items components={infolist.components} columns={columns} fallback="full" context={context} />
            </GridLayout>
        );
    }
    // The page's cards (core's `pageCards`): each run of entries between the sections sits in a card of its own.
    const cards = pageCards(infolist.components, 'view');
    const inColumn = !!after && cards.every((card) => card.framed) && !!mainColumn(infolist.components, 'view');
    return (
        <GridLayout columns={columns}>
            {cards.map((card, index) =>
                card.framed ? (
                    <Items
                        key={index}
                        components={card.components}
                        columns={columns}
                        fallback="full"
                        context={inColumn ? { ...context, after } : context}
                    />
                ) : (
                    <div key={index} className="col-span-full min-w-0">
                        <SectionCard>
                            <SectionBody>
                                <GridLayout columns={columns}>
                                    <Items
                                        components={card.components}
                                        columns={columns}
                                        fallback="full"
                                        context={{ ...context, nested: true }}
                                    />
                                </GridLayout>
                            </SectionBody>
                        </SectionCard>
                    </div>
                ),
            )}
            {!inColumn && after && <div className="col-span-full flex min-w-0 flex-col gap-3 sm:gap-5">{after}</div>}
        </GridLayout>
    );
}

// A formatted text without a label reads as the card's own, between rules that part it from the entries around it.
const ARTICLE = 'not-first:border-t not-first:pt-5 not-last:border-b not-last:pb-5';

// `fallback` is the span of a component without a `columnSpan`, where a short fact still takes one column. An infolist
// holds no fields, so a field shows nothing.
function Items({
    components,
    columns,
    fallback,
    context,
}: {
    components: Component[];
    columns: PerSize<number>;
    fallback: ColumnSpan;
    context: Context;
}) {
    return shownComponents(components, 'view').map((component, index) => {
        if (isCustomEntry(component)) {
            const span = gridItem(columns, component, fallback);
            return (
                <div
                    key={`entry-${component.name}`}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <EntryView
                        component={component}
                        value={context.values[component.name]}
                        url={context.urls[component.name]}
                        values={context.values}
                        idPrefix={context.idPrefix}
                    />
                </div>
            );
        }
        if (isCustomLayout(component)) {
            const span = gridItem(columns, component, fallback);
            const one = gridColumns({});
            // Each component it holds is a slot of its own, in a grid of one column.
            const slots = shownComponents(component.children, 'view').map((child, slot) => (
                <GridLayout key={slot} columns={one}>
                    <Items components={[child]} columns={one} fallback="full" context={context} />
                </GridLayout>
            ));
            return (
                <div
                    key={`layout-${index}`}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <CustomLayoutView component={component} slots={slots} />
                </div>
            );
        }
        if (!isBuiltin(component)) {
            return (
                <div key={index} className="col-span-full">
                    <UnknownComponent name={component.component} />
                </div>
            );
        }
        const span = gridItem(
            columns,
            placement(component),
            fallback === 'full' && isEntry(component) ? entrySpan(component) : fallback,
        );
        if (isLayout(component)) {
            return (
                <div
                    key={`layout-${index}`}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <Layout component={component} context={context} />
                </div>
            );
        }
        if (isEntry(component)) {
            return (
                <div
                    key={`entry-${component.name}`}
                    className={cn('min-w-0', span.className, context.nested && isArticle(component) && ARTICLE)}
                    style={span.style as CSSProperties}
                >
                    <EntryView
                        component={component}
                        value={context.values[component.name]}
                        url={context.urls[component.name]}
                        values={context.values}
                        fallback={fallbackLocale(context.values, component.name)}
                        renderSuffixAction={context.renderSuffixAction}
                        nested={context.nested}
                        idPrefix={context.idPrefix}
                        renderSchema={(children, columns, states, index, fits) => (
                            <GridLayout columns={columns} fits={fits}>
                                <Items
                                    components={children}
                                    columns={columns}
                                    fallback={1}
                                    context={{
                                        ...context,
                                        values: states.values,
                                        urls: states.urls,
                                        idPrefix: `${context.idPrefix ?? ''}${component.name}.${index}.`,
                                        renderSuffixAction: undefined,
                                    }}
                                />
                            </GridLayout>
                        )}
                    />
                </div>
            );
        }
        if (isStaticContent(component)) {
            return (
                <div
                    key={`content-${index}`}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <StaticContentView component={component} />
                </div>
            );
        }
        return null;
    });
}

// A group that stacks its components without columns or a condition of its own.
function isColumn(component: Component): component is Extract<BuiltinComponent, { component: 'Group' }> {
    return (
        isBuiltin(component) &&
        component.component === 'Group' &&
        !Object.values(component.columns ?? {}).some((count) => count > 1)
    );
}

// A section's, a tab's and a step's components are laid out in the infolist's columns unless they set their own, and
// those of a grid, a group or a fieldset in its own.
function Layout({ component, context }: { component: LayoutComponent; context: Context }) {
    const infolistColumns = (children: Component[], context: Context) => (
        <GridLayout columns={context.columns} className={cn(context.nested && FACTS)}>
            <Items components={children} columns={context.columns} fallback="full" context={context} />
        </GridLayout>
    );
    const laidOut = (children: Component[], columns: ResponsiveCount | undefined, context: Context) =>
        columns && Object.keys(columns).length > 0
            ? ownColumns(children, gridColumns(columns), context)
            : infolistColumns(children, context);
    const ownColumns = (children: Component[], columns: PerSize<number>, within = context) => (
        <GridLayout columns={columns} className={cn(within.nested && FACTS)}>
            <Items components={children} columns={columns} fallback={1} context={within} />
        </GridLayout>
    );
    switch (component.component) {
        case 'Section':
            return (
                <SectionLayout
                    component={component}
                    invalid={false}
                    nested={context.nested}
                    count={listCount(component.children, {
                        ...context.values,
                        ...(component.lazy && context.lazyEntries[component.lazy]?.values),
                    })}
                    renderRecordAction={context.renderHeaderAction}
                >
                    {component.lazy ? (
                        <LazySection section={component.lazy} heading={component.heading} context={context}>
                            {(loaded) => laidOut(component.children, component.columns, { ...loaded, nested: true })}
                        </LazySection>
                    ) : (
                        laidOut(component.children, component.columns, { ...context, nested: true })
                    )}
                </SectionLayout>
            );
        case 'Grid':
        case 'Group':
            return ownColumns(component.children, gridColumns(component.columns ?? {}));
        case 'Flex':
            return (
                <FlexLayout component={component}>
                    {shownComponents(component.children, 'view').map((child, index) => {
                        const item = flexItem(component, child as { grow?: boolean | null });
                        const after = context.after && child === mainColumn([component], 'view') && context.after;
                        const inner = { ...context, after: undefined };
                        const one = gridColumns({});
                        return isColumn(child) ? (
                            <div key={index} className={cn(item, flexColumn(component))}>
                                <Items components={child.children} columns={one} fallback="full" context={inner} />
                                {after}
                            </div>
                        ) : (
                            <div key={index} className={cn(item, after && 'flex flex-col gap-3 sm:gap-5')}>
                                {ownColumns([child], one, inner)}
                                {after}
                            </div>
                        );
                    })}
                </FlexLayout>
            );
        // An infolist holds no fields, so fused ones show only what else the group holds.
        case 'FusedGroup':
            return ownColumns(component.children, gridColumns(component.columns ?? {}));
        case 'Fieldset':
            return (
                <FieldsetLayout component={component}>
                    {ownColumns(component.children, gridColumns(component.columns))}
                </FieldsetLayout>
            );
        case 'Tabs':
            return (
                <TabsLayout
                    component={component}
                    tabs={(component.children as Component[])
                        .filter(
                            (child): child is Extract<BuiltinComponent, { component: 'Tab' }> =>
                                child.component === 'Tab',
                        )
                        .map((tab) => ({ tab, errors: 0 }))}
                    renderTab={(tab) =>
                        laidOut(tab.children, tab.columns, {
                            ...context,
                            nested: context.nested || (component.contained ?? true),
                        })
                    }
                />
            );
        // Only tabs and a wizard hold a tab and a step, and an infolist has no wizard, so one anywhere else shows its
        // components as they are.
        case 'Tab':
        case 'Step':
            return laidOut(component.children, component.columns, context);
        // A date range shows nothing, as its pickers do.
        case 'Wizard':
        case 'DateRangePicker':
            return infolistColumns(component.children, context);
        default:
            return unreachable(component);
    }
}

// The page that a write in flight lands on would replace the entries' states that load before it, so they load after.
function LazySection({
    section,
    heading,
    context,
    children,
}: {
    section: string;
    heading: string;
    context: Context;
    children: (context: Context) => ReactNode;
}) {
    const writing = useIsWriting();
    const states = context.lazyEntries[section];
    if (states) {
        return (
            <LazyFiles section={section}>
                {children({
                    ...context,
                    values: { ...context.values, ...states.values },
                    urls: { ...context.urls, ...states.urls },
                })}
            </LazyFiles>
        );
    }
    const fallback = <EntriesSkeleton label={heading} />;
    return writing ? (
        fallback
    ) : (
        <WhenVisible data={`lazyEntries.${section}`} fallback={fallback}>
            {fallback}
        </WhenVisible>
    );
}

// The section's own prop holds its files.
function LazyFiles({ section, children }: { section: string; children: ReactNode }) {
    const refreshes = use(FileProps) !== null;
    const props = useMemo(() => (refreshes ? [`lazyEntries.${section}`] : null), [refreshes, section]);
    return <FileProps value={props}>{children}</FileProps>;
}

function EntriesSkeleton({ label }: { label: string }) {
    const t = useTranslator();
    return (
        <div className="flex flex-col gap-3" aria-busy>
            <span className="sr-only">{t('infolists.loading', { label })}</span>
            {[0, 1, 2].map((row) => (
                <Skeleton key={row} aria-hidden className="h-5 w-full" />
            ))}
        </div>
    );
}
