import {
    fieldState,
    hasError,
    isBuiltin,
    isContent,
    isCustomEntry,
    isCustomField,
    isCustomLayout,
    isEntry,
    isLayout,
    placement,
    shownComponents,
    shownFields,
    unreachable,
    type Component,
    type BuiltinComponent,
    type ColumnSpan,
    type ContentComponent,
    type CustomLayout,
    type Flex,
    type FormStore,
    type FormValues,
    type LayoutComponent,
    type OptionLabels,
    type ResponsiveCount,
    type Tab,
} from '@halogenhq/core';
import { pageCards } from '@halogenhq/core/page-cards';
import { gridColumns, gridItem, type PerSize } from '@halogenhq/core/grid';
import { router } from '@inertiajs/react';
import { type CSSProperties, useEffect, useRef } from 'react';
import { Suspense } from '@/components/suspense';
import { ActionsRow, FormActionsProvider } from '@/components/fields/form-actions';
import { GridLayout } from '@/components/fields/grid';
import * as section from '@/components/fields/section';
import { chunks, entryChunk, preload } from '@/components/form/form-chunks';
import {
    BuiltinField,
    HostField,
    inGroup,
    inlineLabel,
    onPage,
    RangeField,
    settled,
    type FormContext,
    type FormFiles,
} from '@/components/form/form-field';
import { UnknownComponent } from '@/components/host-component';
import * as callout from '@/components/layouts/callout';
import * as content from '@/components/layouts/content';
import { CustomLayoutView } from '@/components/layouts/custom-layout';
import * as fieldset from '@/components/layouts/fieldset';
import * as flex from '@/components/layouts/flex';
import * as fusedGroup from '@/components/layouts/fused-group';
import { TableOfContents } from '@/components/layouts/table-of-contents';
import { SectionBody } from '@/components/patterns/section';
import { Skeleton } from '@/components/ui/skeleton';
import { useFocusFirstError } from '@/hooks/use-focus-first-error';
import { cn } from '@/lib/cn';
import { lazyExport } from '@/lib/lazy';

type Props = {
    store: FormStore;
    /** The resource's URL, under which relationship selects search their options. */
    resourceUrl: string;
    /** The labels of the records that the record's relationship fields have chosen, by field. */
    optionLabels?: OptionLabels;
    /** The URLs that the record's entries link to, by name. */
    entryUrls?: Record<string, string>;
    /** The form's `columns`, or for components without a form's schema, as an action's modal, `formColumns`. */
    columns?: ResponsiveCount;
    /** The route key of the record being edited, which a relationship select that ignores it leaves out. */
    recordKey?: string;
    /**
     * What the form's file fields upload for: a resource's form or a schema page's, or an action's modal; and the URLs
     * of the files that the record holds, by field path. A form without it, such as a relation manager's, can't upload.
     */
    files?: FormFiles;
    /** Whether the form lists its sections above its components, with a link to each (`Form::table_of_contents`). */
    tableOfContents?: boolean;
    /**
     * Whether the form is a page's, which shows its components in cards: its sections are cards, and the components
     * between them sit in a card of their own, so that nothing stands loose on the page.
     */
    fillsPage?: boolean;
    // Focused in place of the schema's `autofocus` field, as the field the user was in before the bundle ran.
    autofocus?: string;
    // One row that wraps instead of the form's grid, each field as wide as its control, as a page header's filters.
    row?: boolean;
};

/**
 * The columns of components that come without a form's schema, as an action's modal does: those that a bare
 * `columns(2)` gives a form, as many of two as keep 14rem each.
 */
const formColumns: ResponsiveCount = { default: 1, md: 2 };

const AiAccessContent = lazyExport(chunks.AiAccess, 'AiAccessContent');
const TabsLayout = lazyExport(chunks.Tabs, 'TabsLayout');
const WizardLayout = lazyExport(chunks.Wizard, 'WizardLayout');
const EntryView = lazyExport(entryChunk, 'EntryView');

/**
 * Renders the store's form. Each field shows its value in the store and writes it back, and the store evaluates the
 * fields' `visibleWhen`, `hiddenWhen`, `requiredWhen` and `disabledWhen` as the user edits it, without a request. A
 * conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
 * validate it. Layouts nest components in their `children`, whose fields the form submits as its own, and a layout
 * hides while its conditions hide it or every one of its components hides. Entries show the record's value under
 * their name, and submit nothing. The host's fields and entries render the components that its asset modules
 * register. The first field with `autofocus` takes the focus when the page opens, and a submit that fails validation
 * focuses the first invalid field. A live field sends the form's state to the server as it changes, and shows what its
 * `after_state_updated` answers: the values it set, and the options of a select it replaced. A field's actions, a row
 * of actions, and a section's and a callout's actions run on the store's state (see `FormStore.runAction`).
 */
export function FormRenderer({
    store,
    resourceUrl,
    optionLabels = {},
    entryUrls = {},
    columns = formColumns,
    recordKey,
    files,
    tableOfContents,
    fillsPage,
    autofocus,
    row = false,
}: Props) {
    const context: FormContext = {
        store,
        resourceUrl,
        optionLabels,
        entryUrls,
        columns: gridColumns(columns),
        recordKey,
        files,
        renderItems,
    };
    const root = useRef<HTMLDivElement>(null);
    useFocusFirstError(root, store.processing, Object.keys(store.errors).length > 0);
    useAutofocus(
        store.operation === 'view' ? undefined : (autofocus ?? store.fields.find((field) => field.autofocus)?.name),
    );
    useEffect(() => preload(store.components, store.operation), [store.components, store.operation]);
    const form = row ? (
        <div ref={root} data-halogen-form="" className="flex min-w-0 flex-wrap items-end gap-x-field-x gap-y-field">
            <Items components={store.components} columns={context.columns} fallback="full" context={context} wraps />
        </div>
    ) : (
        <GridLayout ref={root} columns={context.columns} data-halogen-form="">
            {fillsPage ? (
                <Cards components={store.components} context={context} />
            ) : (
                <Items components={store.components} columns={context.columns} fallback="full" context={context} />
            )}
        </GridLayout>
    );
    return (
        <FormActionsProvider value={store}>
            {tableOfContents ? (
                <div className="flex flex-col gap-sections">
                    <TableOfContents headings={sectionHeadings(store.components, store)} />
                    {form}
                </div>
            ) : (
                form
            )}
        </FormActionsProvider>
    );
}

/** The components of a repeater's item or a builder's block, in a grid of their own columns, one column each. */
function renderItems(components: Component[], columns: PerSize<number>, context: FormContext) {
    return (
        <GridLayout columns={columns}>
            <Items components={components} columns={columns} fallback={1} context={context} />
        </GridLayout>
    );
}

// Each spans its `columnSpan`, or else `fallback`, from its `columnStart`. In a `flex`'s row, or one that wraps, each
// takes its place in the row instead.
function Items({
    components,
    columns,
    fallback,
    context,
    flex: row,
    wraps = false,
}: {
    components: Component[];
    columns: PerSize<number>;
    fallback: ColumnSpan;
    context: FormContext;
    flex?: Flex;
    wraps?: boolean;
}) {
    const { operation, states } = context.store;
    const place = (component: Component) =>
        wraps
            ? { className: 'min-w-column max-w-full', style: undefined }
            : row
              ? { className: flex.flexItem(row, component as { grow?: boolean | null }), style: undefined }
              : gridItem(columns, isBuiltin(component) ? placement(component) : component, fallback);
    return shownComponents(components, operation).map((component, index) => {
        if (isCustomField(component)) {
            const state = states.get(component.name) ?? settled;
            const span = place(component);
            return (
                <div
                    key={component.name}
                    hidden={state.hidden}
                    data-halogen-field={component.component}
                    data-halogen-state={context.store.errors[component.name] ? 'invalid' : 'valid'}
                    className={cn('min-w-0', inlineLabel(component, context), span.className)}
                    style={span.style as CSSProperties}
                >
                    <HostField
                        component={inGroup(onPage(component, operation, state.required), context)}
                        state={state}
                        context={context}
                    />
                </div>
            );
        }
        if (isCustomEntry(component)) {
            const span = place(component);
            return (
                <div
                    key={`entry-${component.name}`}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <Suspense fallback={<Skeleton className="h-control" />}>
                        <EntryView
                            component={component}
                            value={context.store.record?.[component.name]}
                            url={context.entryUrls[component.name]}
                            inForm={operation !== 'view'}
                        />
                    </Suspense>
                </div>
            );
        }
        if (isCustomLayout(component)) {
            const span = place(component);
            // Each component it holds is a slot of its own, in a grid of one column.
            const slots = shownComponents(component.children, operation).map((child) =>
                renderItems([child], gridColumns({}), context),
            );
            return (
                <div
                    key={`layout-${index}`}
                    hidden={isHidden(component, context.store)}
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
        const span = place(component);
        // A layout or a content component that its conditions hide stays mounted, as its fields, which carry the
        // conditions too.
        if (isLayout(component)) {
            return (
                <div
                    key={`layout-${index}`}
                    hidden={isHidden(component, context.store)}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <Layout
                        component={component}
                        context={
                            'inlineLabel' in component && component.inlineLabel
                                ? { ...context, inlineLabel: true }
                                : context
                        }
                    />
                </div>
            );
        }
        if (isContent(component)) {
            return (
                <div
                    key={`content-${index}`}
                    hidden={isHiddenByConditions(component, context.store.submitted)}
                    className={cn('min-w-0', span.className)}
                    style={span.style as CSSProperties}
                >
                    <Content component={component} />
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
                    <Suspense fallback={<Skeleton className="h-control" />}>
                        <EntryView
                            component={component}
                            value={context.store.record?.[component.name]}
                            url={context.entryUrls[component.name]}
                            inForm={operation !== 'view'}
                        />
                    </Suspense>
                </div>
            );
        }
        // The store carries a `Hidden` field's value, which nothing shows.
        if (component.component === 'Hidden') return null;
        const state = states.get(component.name) ?? settled;
        return (
            <div
                key={component.name}
                hidden={state.hidden}
                data-halogen-field={component.component}
                data-halogen-state={context.store.errors[component.name] ? 'invalid' : 'valid'}
                className={cn('min-w-0', inlineLabel(component, context), span.className)}
                style={span.style as CSSProperties}
            >
                <BuiltinField
                    component={inGroup(onPage(component, operation, state.required), context)}
                    state={state}
                    context={context}
                />
            </div>
        );
    });
}

/**
 * The components of a page's form in cards (core's `pageCards`): the components that draw their own card show as they
 * are, and each run of the components between them sits in a card of its own, in the form's columns, where a section
 * is drawn flat.
 */
function Cards({ components, context }: { components: Component[]; context: FormContext }) {
    return pageCards(components, context.store.operation).map((card, index) =>
        card.framed ? (
            <Items
                key={index}
                components={card.components}
                columns={context.columns}
                fallback="full"
                context={context}
            />
        ) : (
            <div
                key={index}
                hidden={card.components.every((component) => isHidden(component, context.store))}
                className="col-span-full min-w-0"
            >
                <div data-halogen-card="" className="section-card">
                    <SectionBody>
                        <GridLayout columns={context.columns}>
                            <Items
                                components={card.components}
                                columns={context.columns}
                                fallback="full"
                                context={{ ...context, nested: true }}
                            />
                        </GridLayout>
                    </SectionBody>
                </div>
            </div>
        ),
    );
}

/**
 * A section's, a tab's and a wizard step's components are laid out in the form's columns unless they set their own,
 * and those of a grid, a group, a fieldset or fused fields in their own, taking one column each by default. A flex
 * puts its components in a row, a group has no chrome, and a section inside a card is drawn flat.
 */
function Layout({ component, context }: { component: LayoutComponent; context: FormContext }) {
    const { operation, errors } = context.store;
    const laidOut = (
        children: Component[],
        own: ResponsiveCount | undefined,
        context: FormContext,
        className?: string,
    ) => {
        const columns = own && Object.keys(own).length > 0 ? gridColumns(own) : context.columns;
        return (
            <GridLayout columns={columns} className={className}>
                <Items
                    components={children}
                    columns={columns}
                    fallback={columns === context.columns ? 'full' : 1}
                    context={context}
                />
            </GridLayout>
        );
    };
    const ownColumns = (children: Component[], columns: ResponsiveCount | undefined, inner = context) => {
        const all = gridColumns(columns ?? {});
        return (
            <GridLayout columns={all}>
                <Items components={children} columns={all} fallback={1} context={inner} />
            </GridLayout>
        );
    };
    const invalidFields = (children: Component[]) =>
        shownFields(children, operation).filter(({ name }) => hasError(errors, name)).length;
    switch (component.component) {
        case 'Section': {
            const { saveAlone, processing, uploading } = context.store;
            const fields = shownFields(component.children, operation).map(({ name }) => name);
            return (
                <section.SectionLayout
                    component={component}
                    invalid={invalidFields(component.children) > 0}
                    onSave={saveAlone && (() => saveAlone(fields))}
                    saving={processing || uploading}
                    nested={context.nested}
                >
                    {laidOut(component.children, component.columns, { ...context, nested: true })}
                </section.SectionLayout>
            );
        }
        case 'Grid':
        case 'Group':
            return ownColumns(component.children, component.columns);
        case 'Flex':
            return (
                <flex.FlexLayout component={component}>
                    <Items
                        components={component.children}
                        columns={context.columns}
                        fallback="full"
                        context={context}
                        flex={component}
                    />
                </flex.FlexLayout>
            );
        case 'Fieldset':
            return (
                <fieldset.FieldsetLayout component={component}>
                    {ownColumns(component.children, component.columns)}
                </fieldset.FieldsetLayout>
            );
        case 'FusedGroup': {
            const fused = { ...context, fused: true };
            return (
                <fusedGroup.FusedGroupLayout
                    component={component}
                    errors={shownFields(component.children, operation).flatMap(({ name }) =>
                        hasError(errors, name) ? [errors[name]] : [],
                    )}
                >
                    {ownColumns(component.children, fusedGroup.rowColumns(component), fused)}
                </fusedGroup.FusedGroupLayout>
            );
        }
        case 'Tabs': {
            const contained = component.contained ?? true;
            const inner = contained ? { ...context, nested: true } : context;
            return (
                <Suspense fallback={<LayoutPlaceholder />}>
                    <TabsLayout
                        component={component}
                        tabs={shownComponents(component.children as Component[], operation)
                            .filter(
                                (child): child is Extract<BuiltinComponent, { component: 'Tab' }> =>
                                    child.component === 'Tab',
                            )
                            .filter((tab) => !isHidden(tab, context.store))
                            .map((tab) => ({
                                tab,
                                errors: invalidFields(tab.children),
                                count: badgeCount(tab, context.store.values),
                            }))}
                        renderTab={(tab) => laidOut(tab.children, tab.columns, inner)}
                    />
                </Suspense>
            );
        }
        case 'Wizard':
            return (
                <Suspense fallback={<LayoutPlaceholder />}>
                    <WizardLayout
                        component={component}
                        operation={operation}
                        steps={shownComponents(component.children as Component[], operation)
                            .filter(
                                (child): child is Extract<BuiltinComponent, { component: 'Step' }> =>
                                    child.component === 'Step',
                            )
                            .filter((step) => !isHidden(step, context.store))
                            .map((step) => ({
                                step,
                                fields: shownFields(step.children, operation).map(({ name }) => name),
                                errors: invalidFields(step.children),
                            }))}
                        renderStep={(step) => laidOut(step.children, step.columns, context)}
                        validate={context.store.validate}
                        validating={context.store.validating}
                        processing={context.store.processing}
                    />
                </Suspense>
            );
        case 'DateRangePicker':
            return <RangeField component={component} context={context} />;
        // Only tabs and a wizard hold a tab and a step, so one anywhere else shows its components as they are.
        case 'Tab':
        case 'Step':
            return laidOut(component.children, component.columns, context);
        default:
            return unreachable(component);
    }
}

/** A content component: a callout, a row of actions, a placeholder, a prime, or the user's AI access. */
function Content({ component }: { component: ContentComponent }) {
    switch (component.component) {
        case 'Callout':
            return <callout.CalloutView component={component} />;
        case 'Actions':
            return <ActionsRow actions={component.actions} />;
        case 'EmptyState':
            return <content.EmptyStateView component={component} />;
        case 'Text':
            return <content.TextView component={component} />;
        case 'Icon':
            return <content.IconView component={component} />;
        case 'Image':
            return <content.ImageView component={component} />;
        case 'UnorderedList':
            return <content.UnorderedListView component={component} />;
        case 'AiAccess':
            return (
                <Suspense fallback={null}>
                    <AiAccessContent />
                </Suspense>
            );
        default:
            return unreachable(component);
    }
}

/** What decides whether the page shows a component now: the fields' states, the values submitted, and the page. */
type Shown = Pick<FormStore, 'states' | 'submitted' | 'operation'>;

/** Whether the conditions of a layout or a content component hide it over the values that the form submits. */
function isHiddenByConditions(component: LayoutComponent | CustomLayout | ContentComponent, values: FormValues) {
    return 'visibleWhen' in component || 'hiddenWhen' in component ? fieldState(component, values).hidden : false;
}

/**
 * Whether the page hides `component` now: a field that its state hides, a layout or a content component that its
 * conditions hide, and a layout every one of whose components hides, so that no empty layout shows.
 */
function isHidden(component: Component, store: Shown): boolean {
    const { states, submitted, operation } = store;
    if (isCustomField(component)) return states.get(component.name)?.hidden ?? false;
    if (isCustomLayout(component) || (isBuiltin(component) && isLayout(component))) {
        if (isHiddenByConditions(component, submitted)) return true;
        const children = shownComponents(component.children, operation);
        return component.children.length > 0 && children.every((child) => isHidden(child, store));
    }
    if (!isBuiltin(component) || isEntry(component)) return false;
    if (isContent(component)) return isHiddenByConditions(component, submitted);
    if (component.component === 'Hidden') return true;
    return states.get(component.name)?.hidden ?? false;
}

/** The headings of the sections that show, in the form's order, inside layouts or not. */
function sectionHeadings(components: Component[], store: Shown): string[] {
    return shownComponents(components, store.operation).flatMap((component) => {
        if (!isBuiltin(component) || !isLayout(component) || isHidden(component, store)) return [];
        const inner = sectionHeadings(component.children, store);
        return component.component === 'Section' ? [component.heading, ...inner] : inner;
    });
}

/** How many items the relationship field that a tab's `badgeCount` names holds now, as the user picks them. */
function badgeCount(tab: Tab, values: FormValues) {
    if (!tab.badgeCount) return undefined;
    const value = values[tab.badgeCount];
    return Array.isArray(value) ? value.length : 0;
}

/**
 * Focuses the control of the field `name` when the page opens: on a full load, and after a visit to the page, which
 * otherwise focuses the page's heading.
 */
function useAutofocus(name: string | undefined) {
    useEffect(() => {
        if (!name) return;
        const focus = () => document.getElementById(name)?.focus({ preventScroll: true });
        focus();
        return router.on('navigate', focus);
    }, [name]);
}

/** Holds the place of tabs or a wizard while its chunk loads: the row of its tabs or steps, and a box below. */
function LayoutPlaceholder() {
    return (
        <div aria-hidden="true" className="flex flex-col gap-4">
            <Skeleton className="h-8 pointer-coarse:h-(--control-h)" />
            <Skeleton className="min-h-40" />
        </div>
    );
}
