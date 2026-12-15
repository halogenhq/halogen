import {
    isBuiltin,
    isCustomEntry,
    isCustomLayout,
    isEntry,
    isLayout,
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
} from '@halogenhq/core';
import { pageCards } from '@halogenhq/core/page-cards';
import { gridColumns, gridItem, type PerSize } from '@halogenhq/core/grid';
import { WhenVisible } from '@inertiajs/react';
import type { CSSProperties, ReactNode } from 'react';
import { EntryView, type RenderSuffixAction } from '@/components/entries/entry';
import { GridLayout } from '@/components/fields/grid';
import { UnknownComponent } from '@/components/host-component';
import { SectionLayout } from '@/components/fields/section';
import { CustomLayoutView } from '@/components/layouts/custom-layout';
import { FieldsetLayout } from '@/components/layouts/fieldset';
import { FlexLayout, flexItem } from '@/components/layouts/flex';
import { TabsLayout } from '@/components/layouts/tabs';
import { SectionBody } from '@/components/patterns/section';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

type Props = {
    infolist: Infolist;
    /** The record, with the states of the entries outside lazy sections. */
    record: ResourceRecord;
    /** The URLs that the record's entries link to, by name. */
    entryUrls: Record<string, string>;
    /** The states of the entries of each lazy section that has loaded, by the section's key. */
    lazyEntries?: Record<string, EntryStates>;
    /** Renders an entry's suffix action on the record, which only a record's View page runs. */
    renderSuffixAction?: RenderSuffixAction;
    /** Renders a record action of a section's header on the record, which only a record's View page runs. */
    renderHeaderAction?: RenderSuffixAction;
    /**
     * Whether the infolist is a page's, which shows its entries in cards: its sections are cards, and the entries
     * between them sit in a card of their own, so that no entry stands loose on the page.
     */
    fillsPage?: boolean;
};

/** What every component of the infolist renders with: the entries' values and URLs, and the infolist's columns. */
type Context = {
    values: Record<string, unknown>;
    urls: Record<string, string>;
    lazyEntries: Record<string, EntryStates>;
    columns: PerSize<number>;
    renderSuffixAction?: RenderSuffixAction;
    renderHeaderAction?: RenderSuffixAction;
    /** Whether the components are inside a card, where a section is drawn flat rather than as a card of its own. */
    nested?: boolean;
};

/**
 * Renders a resource's infolist on the View page: its entries, each with its value in the record, inside the same
 * sections, grids, groups, fieldsets and tabs as a form's. A lazy section shows placeholders until its entries' states
 * load, which it asks for as the prop `lazyEntries.<key>` once it scrolls into view (`<WhenVisible>`, D33). An entry's
 * suffix action follows its value as `renderSuffixAction` draws it, and a section's record actions sit in its header as
 * `renderHeaderAction` draws them.
 */
export function InfolistRenderer({
    infolist,
    record,
    entryUrls,
    lazyEntries = {},
    renderSuffixAction,
    renderHeaderAction,
    fillsPage,
}: Props) {
    const columns = gridColumns(infolist.columns);
    const context = { values: record, urls: entryUrls, lazyEntries, columns, renderSuffixAction, renderHeaderAction };
    if (!fillsPage) {
        return (
            <GridLayout columns={columns}>
                <Items components={infolist.components} columns={columns} fallback="full" context={context} />
            </GridLayout>
        );
    }
    // The page's cards (core's `pageCards`): each run of entries between the sections sits in a card of its own.
    return (
        <GridLayout columns={columns}>
            {pageCards(infolist.components, 'view').map((card, index) =>
                card.framed ? (
                    <Items
                        key={index}
                        components={card.components}
                        columns={columns}
                        fallback="full"
                        context={context}
                    />
                ) : (
                    <div key={index} className="col-span-full min-w-0">
                        <div data-halogen-card="" className="section-card">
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
                        </div>
                    </div>
                ),
            )}
        </GridLayout>
    );
}

/**
 * The components of a grid of `columns` columns at each container size. Each spans its `columnSpan`, or else `fallback`,
 * from its `columnStart`. An infolist holds no fields, so a field shows nothing.
 */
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
        const span = gridItem(columns, placement(component), fallback);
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
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <EntryView
                        component={component}
                        value={context.values[component.name]}
                        url={context.urls[component.name]}
                        renderSuffixAction={context.renderSuffixAction}
                        nested={context.nested}
                        renderSchema={(children, columns, states) => (
                            <GridLayout columns={columns}>
                                <Items
                                    components={children}
                                    columns={columns}
                                    fallback={1}
                                    context={{
                                        ...context,
                                        values: states.values,
                                        urls: states.urls,
                                        renderSuffixAction: undefined,
                                    }}
                                />
                            </GridLayout>
                        )}
                    />
                </div>
            );
        }
        return null;
    });
}

/**
 * A section's and a tab's components are laid out in the infolist's columns, and those of a grid, a group or a
 * fieldset in its own, taking one column each by default.
 */
function Layout({ component, context }: { component: LayoutComponent; context: Context }) {
    const infolistColumns = (children: Component[], context: Context) => (
        <GridLayout columns={context.columns}>
            <Items components={children} columns={context.columns} fallback="full" context={context} />
        </GridLayout>
    );
    const ownColumns = (children: Component[], columns: PerSize<number>) => (
        <GridLayout columns={columns}>
            <Items components={children} columns={columns} fallback={1} context={context} />
        </GridLayout>
    );
    switch (component.component) {
        case 'Section':
            return (
                <SectionLayout
                    component={component}
                    invalid={false}
                    nested={context.nested}
                    renderRecordAction={context.renderHeaderAction}
                >
                    {component.lazy ? (
                        <LazySection section={component.lazy} heading={component.heading} context={context}>
                            {(loaded) => infolistColumns(component.children, { ...loaded, nested: true })}
                        </LazySection>
                    ) : (
                        infolistColumns(component.children, { ...context, nested: true })
                    )}
                </SectionLayout>
            );
        case 'Grid':
        case 'Group':
            return ownColumns(component.children, gridColumns(component.columns ?? {}));
        case 'Flex':
            return (
                <FlexLayout component={component}>
                    {component.children.map((child, index) => (
                        <div key={index} className={flexItem(component, child as { grow?: boolean | null })}>
                            {ownColumns([child], gridColumns({}))}
                        </div>
                    ))}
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
                        infolistColumns(tab.children, {
                            ...context,
                            nested: context.nested || (component.contained ?? true),
                        })
                    }
                />
            );
        // An infolist has no wizard and no fields, so one shows its steps' components as they are, and a date range
        // shows nothing, as its pickers do.
        case 'Wizard':
        case 'Tab':
        case 'Step':
        case 'DateRangePicker':
            return infolistColumns(component.children, context);
        default:
            return unreachable(component);
    }
}

/**
 * The components of the lazy section `section` once their states have loaded, and placeholders until then, which ask
 * for them when they scroll into view. A write in flight holds the request back (see `isWriting`).
 */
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
        return children({
            ...context,
            values: { ...context.values, ...states.values },
            urls: { ...context.urls, ...states.urls },
        });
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

/** Placeholders in the place of a lazy section's entries, until they load. */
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
