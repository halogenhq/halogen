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
    // Relationship selects search their options under it.
    resourceUrl: string;
    // The records that the relationship fields have chosen, by field.
    optionLabels?: OptionLabels;
    // By the entry's name.
    entryUrls?: Record<string, string>;
    // `formColumns` for components without a form's schema, as an action's modal.
    columns?: ResponsiveCount;
    // A relationship select that ignores the record being edited leaves it out.
    recordKey?: string;
    // A form without it, such as a relation manager's, can't upload.
    files?: FormFiles;
    // Lists the form's sections above its components, with a link to each.
    tableOfContents?: boolean;
    // A page's form shows its components in cards: its sections are cards, and the components between them sit in a
    // card of their own.
    fillsPage?: boolean;
    // Focused in place of the schema's `autofocus` field, as the field the user was in before the bundle ran.
    autofocus?: string;
    // One row that wraps instead of the form's grid, each field as wide as its control, as a page header's filters.
    row?: boolean;
};

// Those that a bare `columns(2)` gives a form, as many of two as keep 14rem each.
const formColumns: ResponsiveCount = { default: 1, md: 2 };

const AiAccessContent = lazyExport(chunks.AiAccess, 'AiAccessContent');
const TabsLayout = lazyExport(chunks.Tabs, 'TabsLayout');
const WizardLayout = lazyExport(chunks.Wizard, 'WizardLayout');
const EntryView = lazyExport(entryChunk, 'EntryView');

// A conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
// validate it. A layout hides while its conditions hide it or every one of its components hides. Entries submit
// nothing.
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

// In a grid of their own columns, one column each.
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

// Core's `pageCards`: a component that draws its own card shows as it is, and each run of the others sits in a card of
// its own, where a section is drawn flat.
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

// A section's, a tab's and a wizard step's components are laid out in the form's columns unless they set their own, and
// those of a grid, a group, a fieldset or fused fields in their own.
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

type Shown = Pick<FormStore, 'states' | 'submitted' | 'operation'>;

// Over the values that the form submits.
function isHiddenByConditions(component: LayoutComponent | CustomLayout | ContentComponent, values: FormValues) {
    return 'visibleWhen' in component || 'hiddenWhen' in component ? fieldState(component, values).hidden : false;
}

// A layout every one of whose components hides is hidden too, so that no empty layout shows.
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

// In the form's order, inside layouts or not.
function sectionHeadings(components: Component[], store: Shown): string[] {
    return shownComponents(components, store.operation).flatMap((component) => {
        if (!isBuiltin(component) || !isLayout(component) || isHidden(component, store)) return [];
        const inner = sectionHeadings(component.children, store);
        return component.component === 'Section' ? [component.heading, ...inner] : inner;
    });
}

// The relationship field that the tab's `badgeCount` names holds them, as the user picks them.
function badgeCount(tab: Tab, values: FormValues) {
    if (!tab.badgeCount) return undefined;
    const value = values[tab.badgeCount];
    return Array.isArray(value) ? value.length : 0;
}

// On a full load, and after a visit to the page, which otherwise focuses the page's heading.
function useAutofocus(name: string | undefined) {
    useEffect(() => {
        if (!name) return;
        const focus = () => document.getElementById(name)?.focus({ preventScroll: true });
        focus();
        return router.on('navigate', focus);
    }, [name]);
}

function LayoutPlaceholder() {
    return (
        <div aria-hidden="true" className="flex flex-col gap-4">
            <Skeleton className="h-8 pointer-coarse:h-(--control-h)" />
            <Skeleton className="min-h-40" />
        </div>
    );
}
