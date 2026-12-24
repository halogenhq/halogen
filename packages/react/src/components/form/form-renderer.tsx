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
    isRelated,
    placement,
    shownComponents,
    shownFields,
    unreachable,
    type Component,
    type BuiltinComponent,
    type ColumnSpan,
    type ContentComponent,
    type CustomEntry,
    type CustomField,
    type CustomLayout,
    type EntryComponent,
    type FieldComponent,
    type FieldState,
    type Flex,
    type FormField,
    type FormStore,
    type FormValues,
    type LayoutComponent,
    type Operation,
    type OptionLabels,
    type RelatedLayout,
    type ResponsiveCount,
    type Tab,
} from '@halogenhq/core';
import { pageCards, sharedZone, type PageCard } from '@halogenhq/core/page-cards';
import { gridColumns, gridItem, type PerSize } from '@halogenhq/core/grid';
import { router } from '@inertiajs/react';
import { Fragment, memo, type CSSProperties, type ReactNode, use, useEffect, useMemo, useRef } from 'react';
import { isBlank } from '@/components/columns/placeholder';
import { Suspense } from '@/components/suspense';
import { ActionsRow, FormActionsProvider } from '@/components/fields/form-actions';
import { LabelsInside } from '@/components/fields/field-label';
import { GridLayout } from '@/components/fields/grid';
import * as section from '@/components/fields/section';
import { ZoneContext } from '@/components/fields/zone-context';
import { chunks, entryChunk, preload } from '@/components/form/form-chunks';
import {
    BuiltinField,
    HostField,
    inGroup,
    inlineLabel,
    ListField,
    onPage,
    RangeField,
    ZoneItem,
    type FormContext,
    type FormFiles,
    type ListComponent,
} from '@/components/form/form-field';
import { UnknownComponent } from '@/components/host-component';
import * as callout from '@/components/layouts/callout';
import * as content from '@/components/layouts/content';
import { CustomLayoutView } from '@/components/layouts/custom-layout';
import * as fieldset from '@/components/layouts/fieldset';
import * as flex from '@/components/layouts/flex';
import * as fusedGroup from '@/components/layouts/fused-group';
import { TableOfContents } from '@/components/layouts/table-of-contents';
import { InCard, SectionBody, SectionCard } from '@/components/patterns/section';
import { Separator } from '@/components/ui/separator';
import { Skeleton } from '@/components/ui/skeleton';
import { useFocusFirstError } from '@/hooks/use-focus-first-error';
import { useFormField, useFormSelector } from '@/hooks/use-form-store';
import { useItemContext } from '@/hooks/use-item-context';
import { useKept } from '@/hooks/use-kept';
import { cn } from '@/lib/cn';
import { lazyExport } from '@/lib/lazy';
import { chunks as pageChunks } from '@/lib/page-chunks';

type Props = {
    store: FormStore;
    // The rich editor loads its mentions and blocks under it.
    resourceUrl: string;
    // The selects whose options the server finds ask for them under it: an action's URL for its modal's, and
    // `resourceUrl` otherwise.
    optionsUrl?: string;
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
    // A link at the end of a field's label line, by the field's name. It follows the field in the tab order.
    labelLinks?: Record<string, ReactNode>;
    // One row that wraps instead of the form's grid, each field as wide as its control, as a page header's filters.
    row?: boolean;
};

// Those that a bare `columns(2)` gives a form, as many of two as keep 14rem each.
const formColumns: ResponsiveCount = { default: 1, md: 2 };

const AiAccessContent = lazyExport(chunks.AiAccess, 'AiAccessContent');
const TabsLayout = lazyExport(chunks.Tabs, 'TabsLayout');
const WizardLayout = lazyExport(chunks.Wizard, 'WizardLayout');
const EntryView = lazyExport(entryChunk, 'EntryView');
// The assistant's suggestion for a field, which only a form that got one loads.
const FieldSuggestion = lazyExport(() => import('@/components/form/suggestions'), 'FieldSuggestion');
// Only a form with translatable fields shows it.
const LocaleSwitcher = lazyExport(pageChunks.localeSwitcher, 'LocaleSwitcher');

// A conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
// validate it. A layout hides while its conditions hide it or every one of its components hides. Each part follows what
// it shows of the store alone, so a change draws the fields it reaches and nothing around them.
export function FormRenderer({
    store,
    resourceUrl,
    optionsUrl = resourceUrl,
    optionLabels = {},
    entryUrls = {},
    columns = formColumns,
    recordKey,
    files,
    tableOfContents,
    fillsPage,
    autofocus,
    labelLinks,
    row = false,
}: Props) {
    const components = useFormSelector(store, (form) => form.components);
    const operation = useFormSelector(store, (form) => form.operation);
    // The form's own save moves no focus, since the user goes on typing.
    const submitting = useFormSelector(store, (form) => form.processing && form.autosave !== 'saving');
    const failed = useFormSelector(store, (form) => Object.keys(form.errors).length > 0);
    const focused = useFormSelector(store, (form) => form.fields.find((field) => field.autofocus)?.name);
    const translates = useFormSelector(store, (form) => form.locales !== undefined);
    const given = useKept({
        resourceUrl,
        optionsUrl,
        optionLabels,
        entryUrls,
        columns: gridColumns(columns),
        recordKey,
        files,
    });
    const context = useMemo<FormContext>(
        () => ({ ...given, store, operation, labelLinks, renderItems }),
        [given, store, operation, labelLinks],
    );
    const root = useRef<HTMLDivElement>(null);
    useFocusFirstError(root, submitting, failed);
    useAutofocus(operation === 'view' ? undefined : (autofocus ?? focused));
    useEffect(() => void preload(components, operation), [components, operation]);
    const fields = row ? (
        <div ref={root} data-halogen-form="" className="flex min-w-0 flex-wrap items-start gap-x-3 gap-y-2">
            <Items components={components} columns={context.columns} fallback="full" context={context} wraps />
        </div>
    ) : (
        <GridLayout ref={root} columns={context.columns} data-halogen-form="">
            {fillsPage ? (
                <Cards components={components} context={context} />
            ) : (
                <Items components={components} columns={context.columns} fallback="full" context={context} />
            )}
        </GridLayout>
    );
    // The translatable fields show one content locale at a time, which the switcher above them picks.
    const form = translates ? (
        <div className="flex flex-col gap-3 sm:gap-5">
            <Suspense fallback={<Skeleton className="h-8 w-48" />}>
                <LocaleSwitcher store={store} inAddress={fillsPage} />
            </Suspense>
            {fields}
        </div>
    ) : (
        fields
    );
    return (
        <FormActionsProvider value={store}>
            <LabelsInside value={row}>
                {tableOfContents ? (
                    <div className="@container/form">
                        <div className="flex flex-col gap-3 sm:gap-5">
                            <Contents store={store} />
                            {form}
                        </div>
                    </div>
                ) : (
                    form
                )}
            </LabelsInside>
        </FormActionsProvider>
    );
}

// A form whose sections sit beside each other in a row, from its flex's size, shows them all at once and hides it. It
// stays in the form's chunk: a chunk of its own would cost Edit a request for about a kilobyte.
function Contents({ store }: { store: FormStore }) {
    const headings = useFormSelector(store, (form) => sectionHeadings(form.components, store, form.operation));
    const row = useFormSelector(store, (form) =>
        form.components.find(
            (component): component is Extract<typeof component, { component: 'Flex' }> =>
                component.component === 'Flex',
        ),
    );
    return <TableOfContents headings={headings} hiddenFrom={row ? (row.from ?? 'default') : undefined} />;
}

// In a grid of their own columns, one column each.
function renderItems(components: Component[], columns: PerSize<number>, context: FormContext) {
    return (
        <GridLayout columns={columns}>
            <Items components={components} columns={columns} fallback={1} context={context} />
        </GridLayout>
    );
}

type Place = { className?: string; style?: CSSProperties };

// Each spans its `columnSpan`, or else `fallback`, from its `columnStart`. In a `flex`'s row, or one that wraps, each
// takes its place in the row instead.
const Items = memo(function Items({
    components,
    columns,
    fallback,
    context,
    flex: row,
    wraps = false,
    className: held,
    toggleRows = false,
}: {
    components: Component[];
    columns: PerSize<number>;
    fallback: ColumnSpan;
    context: FormContext;
    flex?: Flex;
    wraps?: boolean;
    className?: string;
    // Draws a toggle that spans the grid as a row of the card, its control at the end.
    toggleRows?: boolean;
}) {
    const placeOf = (component: Component): Place => {
        if (wraps) return { className: 'max-w-full' };
        if (row) return { className: flex.flexItem(row, component as { grow?: boolean | null }) };
        const { className, style } = gridItem(
            columns,
            isBuiltin(component) ? placement(component) : component,
            fallback,
        );
        return {
            className: cn(className, held, toggleRows && isToggleRow(component, fallback) && 'toggle-row'),
            style: style as CSSProperties,
        };
    };
    const zone = useMemo(
        () => (row || wraps || context.operation === 'view' ? undefined : sharedZone(components, context.operation)),
        [row, wraps, components, context.operation],
    );
    const zoneId = zone && `${context.idPrefix ?? ''}${zone.inputs[0].name}-time-zone`;
    const shared = useMemo(
        () => (zone ? { id: zoneId!, timezone: zone.inputs[0].timezone ?? null } : null),
        [zone, zoneId],
    );
    const item = (component: Component, index: number) => {
        const place = placeOf(component);
        if (isCustomField(component)) {
            return <FieldItem key={component.name} component={component} place={place} context={context} />;
        }
        if (isCustomEntry(component)) {
            return <EntryItem key={`entry-${component.name}`} component={component} place={place} context={context} />;
        }
        if (isCustomLayout(component)) {
            return <CustomLayoutItem key={`layout-${index}`} component={component} place={place} context={context} />;
        }
        if (!isBuiltin(component)) {
            return (
                <div key={index} className="col-span-full">
                    <UnknownComponent name={component.component} />
                </div>
            );
        }
        if (isLayout(component)) {
            return <LayoutItem key={`layout-${index}`} component={component} place={place} context={context} />;
        }
        if (isContent(component)) {
            return <ContentItem key={`content-${index}`} component={component} place={place} context={context} />;
        }
        if (isEntry(component)) {
            return <EntryItem key={`entry-${component.name}`} component={component} place={place} context={context} />;
        }
        switch (component.component) {
            // The store carries a `Hidden` field's value, which nothing shows.
            case 'Hidden':
                return null;
            case 'Repeater':
            case 'Builder':
                return <ListItem key={component.name} component={component} place={place} context={context} />;
            default:
                return <FieldItem key={component.name} component={component} place={place} context={context} />;
        }
    };
    const items = shownComponents(components, context.operation).flatMap((component, index) => {
        const shown = item(component, index);
        if (component !== zone?.after) return [shown];
        const { className, style } = gridItem(columns, {}, fallback);
        return [
            shown,
            <ZoneItem
                key="time-zone"
                id={zoneId!}
                inputs={zone.inputs}
                context={context}
                className={cn('min-w-0', className)}
                style={style as CSSProperties}
            />,
        ];
    });
    return <ZoneContext value={shared}>{items}</ZoneContext>;
});

function isToggleRow(component: Component, fallback: ColumnSpan) {
    if (!isBuiltin(component) || component.component !== 'Toggle' || component.inline === false) return false;
    const spans = Object.values(component.columnSpan ?? {});
    return spans.length > 0 ? spans.every((span) => span === 'full') : fallback === 'full';
}

type ItemProps<C> = { component: C; place: Place; context: FormContext };

function FieldItem({
    component,
    place,
    context,
}: ItemProps<CustomField | Exclude<FieldComponent, ListComponent | { component: 'Hidden' }>>) {
    const field = useFormField(context.store, component.name);
    const { state, error } = field;
    return (
        <FieldBox component={component} state={state} error={error} place={place} context={context}>
            {isCustomField(component) ? (
                <HostField
                    component={inGroup(onPage(component, context.operation, state.required), context)}
                    field={field}
                    context={context}
                />
            ) : (
                <BuiltinField
                    component={inGroup(onPage(component, context.operation, state.required), context)}
                    field={field}
                    context={context}
                />
            )}
        </FieldBox>
    );
}

function ListItem({ component, place, context }: ItemProps<ListComponent>) {
    const { store, operation } = context;
    const state = useFormSelector(store, () => store.getField(component.name).state);
    const error = useFormSelector(store, (form) => form.errors[component.name]);
    const { required } = state;
    const shown = useMemo(
        () => inGroup(onPage(component, operation, required), context),
        [component, operation, required, context],
    );
    return (
        <FieldBox component={component} state={state} error={error} place={place} context={context}>
            <ListField component={shown} state={state} error={error} context={context} />
        </FieldBox>
    );
}

function FieldBox({
    component,
    state,
    error,
    place,
    context,
    children,
}: ItemProps<FormField> & { state: FieldState; error?: string; children: ReactNode }) {
    const suggested = useFormSelector(context.store, () => !!context.store.getField(component.name).suggestion);
    const link = context.labelLinks?.[component.name];
    return (
        <div
            hidden={state.hidden}
            data-halogen-field={component.component}
            data-halogen-state={error ? 'invalid' : 'valid'}
            className={cn('min-w-0', link != null && 'relative', inlineLabel(component, context), place.className)}
            style={place.style}
        >
            {children}
            {link != null && <span className="absolute end-0 top-0 flex h-5 items-center">{link}</span>}
            {suggested && (
                <Suspense fallback={null}>
                    <FieldSuggestion
                        store={context.store}
                        component={component}
                        id={(context.idPrefix ?? '') + component.name}
                    />
                </Suspense>
            )}
        </div>
    );
}

function EntryItem({ component, place, context }: ItemProps<EntryComponent | CustomEntry>) {
    const record = useFormSelector(context.store, (form) => form.record);
    return (
        <div className={cn('min-w-0', place.className)} style={place.style}>
            <Suspense fallback={<Skeleton className="h-8" />}>
                <EntryView
                    component={component}
                    value={record?.[component.name]}
                    values={record}
                    url={context.entryUrls[component.name]}
                />
            </Suspense>
        </div>
    );
}

function CustomLayoutItem({ component, place, context }: ItemProps<CustomLayout>) {
    const { store, operation } = context;
    const hidden = useFormSelector(store, () => isHidden(component, store, operation));
    // Each component it holds is a slot of its own, in a grid of one column.
    const slots = useMemo(
        () =>
            shownComponents(component.children, operation).map((child) =>
                renderItems([child], gridColumns({}), context),
            ),
        [component, operation, context],
    );
    return (
        <div hidden={hidden} className={cn('min-w-0', place.className)} style={place.style}>
            <CustomLayoutView component={component} slots={slots} />
        </div>
    );
}

// A layout or a content component that its conditions hide stays mounted, as its fields, which carry the conditions
// too.
function LayoutItem({ component, place, context }: ItemProps<LayoutComponent>) {
    const { store, operation } = context;
    const hidden = useFormSelector(store, () => isHidden(component, store, operation));
    const inlines = 'inlineLabel' in component && !!component.inlineLabel;
    const inner = useMemo(() => (inlines ? { ...context, inlineLabel: true } : context), [inlines, context]);
    return (
        <div hidden={hidden} className={cn('min-w-0', place.className)} style={place.style}>
            {isRelated(component) ? (
                <RelatedRecord component={component} context={inner} />
            ) : (
                <Layout component={component} context={inner} />
            )}
        </div>
    );
}

// The layout's fields are the related record's, in a form of its own.
function RelatedRecord({ component, context }: { component: RelatedLayout; context: FormContext }) {
    const { name } = component.relationship;
    const record = context.store.related(name);
    const path = `${name}.`;
    const own = useItemContext(
        context,
        record,
        `${context.idPrefix ?? ''}${path}`,
        `${context.fieldPath ?? ''}${path}`,
    );
    return <Layout component={component} context={own} />;
}

function ContentItem({ component, place, context }: ItemProps<ContentComponent>) {
    const { store, operation } = context;
    const hidden = useFormSelector(store, () => isHidden(component, store, operation));
    return (
        <div hidden={hidden} className={cn('min-w-0', place.className)} style={place.style}>
            <Content component={component} />
        </div>
    );
}

// A form's own `maxWidth` lifts it (`formWidth`).
const CARD_WIDTH = 'max-w-[var(--form-width,48rem)]';

// What stands under the cards ends where the widest does.
export function cardsWidth(components: Component[], operation: Operation) {
    return pageCards(components, operation).some((card) => card.fills) ? undefined : CARD_WIDTH;
}

// Core's `pageCards`: a component that draws its own card shows as it is, and each run of the others sits in a card of
// its own, where a section is drawn flat. In a card that holds the whole form, a line parts them.
function Cards({ components, context }: { components: Component[]; context: FormContext }) {
    const { store, operation, columns } = context;
    const cards = useMemo(() => pageCards(components, operation), [components, operation]);
    const nested = useNested(context);
    const inCard = use(InCard);
    const first = useFormSelector(store, () => cards.findIndex((card) => !isEmpty(card, context)));
    return cards.map((card, index) => (
        <Fragment key={index}>
            {inCard && index > first && <CardSeparator card={card} context={context} />}
            {card.framed ? (
                <Items
                    components={card.components}
                    columns={columns}
                    fallback="full"
                    context={context}
                    className={card.fills ? undefined : CARD_WIDTH}
                />
            ) : (
                <Card card={card} context={nested} />
            )}
        </Fragment>
    ));
}

function isEmpty({ components }: PageCard, { store, operation }: FormContext) {
    return components.every((component) => isHidden(component, store, operation));
}

function CardSeparator({ card, context }: { card: PageCard; context: FormContext }) {
    const empty = useFormSelector(context.store, () => isEmpty(card, context));
    return empty ? null : <Separator className="col-span-full" />;
}

function Card({ card, context }: { card: PageCard; context: FormContext }) {
    const { components, fills } = card;
    const { store, columns } = context;
    const hidden = useFormSelector(store, () => isEmpty(card, context));
    return (
        <div hidden={hidden} className={cn('col-span-full min-w-0', !fills && CARD_WIDTH)}>
            <SectionCard>
                <SectionBody>
                    <GridLayout columns={columns}>
                        <Items components={components} columns={columns} fallback="full" context={context} />
                    </GridLayout>
                </SectionBody>
            </SectionCard>
        </div>
    );
}

function useNested(context: FormContext): FormContext {
    return useMemo(() => ({ ...context, nested: true }), [context]);
}

// A section's, a tab's and a wizard step's components are laid out in the form's columns unless they set their own, and
// those of a grid, a group, a fieldset or fused fields in their own.
function Layout({ component, context }: { component: LayoutComponent; context: FormContext }) {
    switch (component.component) {
        case 'Section':
            return <FormSection component={component} context={context} />;
        case 'Grid':
        case 'Group':
            return <OwnColumns components={component.children} columns={component.columns} context={context} />;
        case 'Flex':
            return (
                <flex.FlexLayout component={component} className="controls-fill">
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
                    <OwnColumns components={component.children} columns={component.columns} context={context} />
                </fieldset.FieldsetLayout>
            );
        case 'FusedGroup':
            return <FormFusedGroup component={component} context={context} />;
        case 'Tabs':
            return <FormTabs component={component} context={context} />;
        case 'Wizard':
            return <FormWizard component={component} context={context} />;
        case 'DateRangePicker':
            return <RangeField component={component} context={context} />;
        // Only tabs and a wizard hold a tab and a step, so one anywhere else shows its components as they are.
        case 'Tab':
        case 'Step':
            return <LaidOut components={component.children} columns={component.columns} context={context} />;
        default:
            return unreachable(component);
    }
}

function LaidOut({
    components,
    columns: own,
    context,
    toggleRows,
}: {
    components: Component[];
    columns?: ResponsiveCount;
    context: FormContext;
    toggleRows?: boolean;
}) {
    const columns = useMemo(
        () => (own && Object.keys(own).length > 0 ? gridColumns(own) : context.columns),
        [own, context.columns],
    );
    return (
        <GridLayout columns={columns}>
            <Items
                components={components}
                columns={columns}
                fallback={columns === context.columns ? 'full' : 1}
                context={context}
                toggleRows={toggleRows}
            />
        </GridLayout>
    );
}

function OwnColumns({
    components,
    columns: own,
    context,
}: {
    components: Component[];
    columns?: ResponsiveCount;
    context: FormContext;
}) {
    const columns = useMemo(() => gridColumns(own ?? {}), [own]);
    return renderItems(components, columns, context);
}

function FormSection({ component, context }: { component: SectionComponent; context: FormContext }) {
    const { store, operation } = context;
    const names = useMemo(() => fieldNames(component.children, operation), [component, operation]);
    const invalid = useFormSelector(store, (form) => names.some((name) => hasError(form.errors, name)));
    const saves = useFormSelector(store, (form) => form.isEditing);
    const saving = useFormSelector(store, (form) => form.processing || form.uploading);
    const nested = useNested(context);
    return (
        <section.SectionLayout
            component={component}
            invalid={invalid}
            onSave={saves ? () => store.saveAlone(names) : undefined}
            saving={saving}
            nested={context.nested}
        >
            <LaidOut
                components={component.children}
                columns={component.columns}
                context={nested}
                toggleRows={!!component.aside && operation !== 'view'}
            />
        </section.SectionLayout>
    );
}

function FormFusedGroup({ component, context }: { component: FusedGroupComponent; context: FormContext }) {
    const { store, operation } = context;
    const names = useMemo(() => fieldNames(component.children, operation), [component, operation]);
    const errors = useFormSelector(store, (form) =>
        names.flatMap((name) => (hasError(form.errors, name) ? [form.errors[name]] : [])),
    );
    const blank = useFormSelector(store, (form) => names.every((name) => isBlank(form.values[name])));
    const columns = useMemo(() => fusedGroup.rowColumns(component), [component]);
    const fused = useMemo(() => ({ ...context, fused: true }), [context]);
    return (
        <fusedGroup.FusedGroupLayout
            component={component}
            errors={errors}
            readOnly={operation === 'view'}
            blank={blank}
        >
            <OwnColumns components={component.children} columns={columns} context={fused} />
        </fusedGroup.FusedGroupLayout>
    );
}

function FormTabs({ component, context }: { component: TabsComponent; context: FormContext }) {
    const nested = useNested(context);
    const inner = (component.contained ?? true) ? nested : context;
    const tabs = useParts(component.children as Component[], isTab, context);
    const counts = useFormSelector(context.store, (form) => tabs.map(({ part }) => badgeCount(part, form.values)));
    return (
        <Suspense fallback={<LayoutPlaceholder />}>
            <TabsLayout
                component={component}
                tabs={tabs.map(({ part, errors }, index) => ({ tab: part, errors, count: counts[index] }))}
                renderTab={(tab) => <LaidOut components={tab.children} columns={tab.columns} context={inner} />}
            />
        </Suspense>
    );
}

function FormWizard({ component, context }: { component: WizardComponent; context: FormContext }) {
    const { store, operation } = context;
    const steps = useParts(component.children as Component[], isStep, context);
    const validating = useFormSelector(store, (form) => form.validating);
    const processing = useFormSelector(store, (form) => form.processing);
    return (
        <Suspense fallback={<LayoutPlaceholder />}>
            <WizardLayout
                component={component}
                operation={operation}
                steps={steps.map(({ part, fields, errors }) => ({ step: part, fields, errors }))}
                renderStep={(step) => <LaidOut components={step.children} columns={step.columns} context={context} />}
                validate={store.validate}
                validating={validating}
                processing={processing}
            />
        </Suspense>
    );
}

type SectionComponent = Extract<BuiltinComponent, { component: 'Section' }>;
type FusedGroupComponent = Extract<BuiltinComponent, { component: 'FusedGroup' }>;
type TabsComponent = Extract<BuiltinComponent, { component: 'Tabs' }>;
type WizardComponent = Extract<BuiltinComponent, { component: 'Wizard' }>;
type TabComponent = Extract<BuiltinComponent, { component: 'Tab' }>;
type StepComponent = Extract<BuiltinComponent, { component: 'Step' }>;

const isTab = (component: Component): component is TabComponent => component.component === 'Tab';
const isStep = (component: Component): component is StepComponent => component.component === 'Step';

// The tabs or the steps that show, each with its fields' names and how many of them have an error.
function useParts<Part extends TabComponent | StepComponent>(
    children: Component[],
    isPart: (component: Component) => component is Part,
    { store, operation }: FormContext,
) {
    const parts = useMemo(
        () =>
            shownComponents(children, operation)
                .filter(isPart)
                .map((part) => ({ part, fields: fieldNames(part.children, operation) })),
        [children, isPart, operation],
    );
    const hidden = useFormSelector(store, () => parts.map(({ part }) => isHidden(part, store, operation)));
    const errors = useFormSelector(store, (form) =>
        parts.map(({ fields }) => fields.filter((name) => hasError(form.errors, name)).length),
    );
    return parts.map((part, index) => ({ ...part, errors: errors[index] })).filter((_, index) => !hidden[index]);
}

function fieldNames(components: Component[], operation: Operation): string[] {
    return shownFields(components, operation).map(({ name }) => name);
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

// Over the values that the form submits.
function isHiddenByConditions(component: LayoutComponent | CustomLayout | ContentComponent, values: FormValues) {
    return 'visibleWhen' in component || 'hiddenWhen' in component ? fieldState(component, values).hidden : false;
}

// A layout every one of whose components hides is hidden too, and so is a row of actions none of which shows, so that
// neither leaves an empty row.
function isHidden(component: Component, store: FormStore, operation: Operation): boolean {
    const { states, submitted } = store.getSnapshot();
    if (isCustomField(component)) return states.get(component.name)?.hidden ?? false;
    if (isBuiltin(component) && isRelated(component)) {
        return states.get(component.relationship.name)?.hidden ?? false;
    }
    if (isCustomLayout(component) || (isBuiltin(component) && isLayout(component))) {
        if (isHiddenByConditions(component, submitted)) return true;
        const children = shownComponents(component.children, operation);
        return component.children.length > 0 && children.every((child) => isHidden(child, store, operation));
    }
    if (!isBuiltin(component) || isEntry(component)) return false;
    if (isContent(component)) {
        if (component.component === 'Actions' && !component.actions.some((action) => store.actionState(action)))
            return true;
        return isHiddenByConditions(component, submitted);
    }
    if (component.component === 'Hidden') return true;
    return states.get(component.name)?.hidden ?? false;
}

// In the form's order, inside layouts or not, but not those of a related record, whose form is its own.
export function sectionHeadings(components: Component[], store: FormStore, operation: Operation): string[] {
    return shownComponents(components, operation).flatMap((component) => {
        if (!isBuiltin(component) || !isLayout(component) || isRelated(component)) return [];
        if (isHidden(component, store, operation)) return [];
        const inner = sectionHeadings(component.children, store, operation);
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
            <Skeleton className="h-8 pointer-coarse:h-11" />
            <Skeleton className="min-h-40" />
        </div>
    );
}
