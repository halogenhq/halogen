import {
    type Breakpoints,
    type Filter,
    type FiltersFormSection,
    type FiltersLayout,
    type FilterValue,
    type Table,
} from '@halogenhq/core';
import {
    changedFilters,
    defersFilters,
    filtersFormParts,
    isCollapsible,
    shownFilters,
    sidebarSide,
} from '@halogenhq/core/filters';
import { cn } from 'cn';
import { ChevronDownIcon, FilterIcon } from 'lucide-react';
import { lazy, Suspense, useEffect, useId, useRef, useState, type ComponentProps, type ReactNode } from 'react';
import { gridColumns, GridLayout } from '@/components/fields/grid';
import type { FilterProps } from '@/components/filters/filter-select';
import { QueryFilter } from '@/components/filters/query-filter';
import { SelectFilter } from '@/components/filters/select-filter';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import { AliasedIcon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Skeleton } from '@/components/ui/skeleton';
import type { FilterLabels } from '@/hooks/use-filter-labels';
import { useTranslator } from '@/lib/i18n';

// The controls that only some lists draw load with the first list that has one: the date filter's calendar, the
// query builder, a custom filter's form, the "Add filter" menu, and the dropdown, the modal or the phone's sheet that
// opens the filters behind a button.
const DateFilter = lazy(() =>
    import('@/components/filters/date-filter').then((module) => ({ default: module.DateFilter })),
);
const QueryBuilderFilter = lazy(() =>
    import('@/components/filters/query-builder').then((module) => ({ default: module.QueryBuilderFilter })),
);
const FormFilter = lazy(() =>
    import('@/components/filters/form-filter').then((module) => ({ default: module.FormFilter })),
);
const AddFilterMenu = lazy(() =>
    import('@/components/filters/add-filter-menu').then((module) => ({ default: module.AddFilterMenu })),
);
const FiltersPopup = lazy(() =>
    import('@/components/filters/filters-popup').then((module) => ({ default: module.FiltersPopup })),
);

export type FiltersProps = {
    table: Pick<
        Table,
        | 'filters'
        | 'filtersFormColumns'
        | 'filtersFormSchema'
        | 'filtersFormWidth'
        | 'filtersFormMaxHeight'
        | 'deferFilters'
    >;
    layout: FiltersLayout;
    /** The `filter[..]` values that the list applied, by filter name. */
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    /** The URL of the resource, under which a relationship filter searches its options. */
    optionsUrl: string;
    /** Visits the list with `values` as its filters. */
    onApply: (values: Record<string, FilterValue>) => void;
    onReset: () => void;
};

/** The columns of the filters above or below the table without `filtersFormColumns`. */
const INLINE_COLUMNS: Breakpoints<number> = { sm: 2, lg: 4 };

/** The columns of the filters in a dropdown, a modal, a sheet or a sidebar without `filtersFormColumns`. */
export const STACKED_COLUMNS: Breakpoints<number> = { default: 1 };

/** How long, in milliseconds, a live list waits for the user to stop writing a rule or a form's field. */
const WRITING_DELAY = 500;

/**
 * A table's filters beside its records: above or below them, or in a sidebar before or after them, collapsible with a
 * Show or Hide filters button under a collapsible layout. They are a group named "Filters".
 */
export function FiltersPanel(props: FiltersProps) {
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const columns = sidebarSide(props.layout) ? STACKED_COLUMNS : INLINE_COLUMNS;
    const form = (
        <div role="group" aria-label={t('table.filters.label')}>
            <FiltersForm {...props} deferred={defersFilters(props.table, props.layout)} defaultColumns={columns} />
        </div>
    );
    if (!isCollapsible(props.layout)) return form;
    return (
        <Collapsible open={open} onOpenChange={setOpen} className="flex flex-col gap-3">
            <CollapsibleTrigger render={<Button variant="outline" size="sm" className="self-start" />}>
                <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
                {open ? t('table.filters.hide') : t('table.filters.show')}
            </CollapsibleTrigger>
            <CollapsibleContent keepMounted>{form}</CollapsibleContent>
        </Collapsible>
    );
}

/**
 * A Filters button that counts the filters that apply, which opens them: in a dropdown, in a modal, or on a phone, in a
 * sheet, whose button says how many apply, as "Filters (2)".
 */
export function FiltersTrigger({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    return (
        <Suspense fallback={<FiltersButton values={props.values} sheet={sheet} disabled />}>
            <FiltersPopup {...props} sheet={sheet} />
        </Suspense>
    );
}

/** The button that opens the filters, with the count of those that apply. */
export function FiltersButton({
    values,
    sheet,
    ...props
}: ComponentProps<typeof Button> & { values: Record<string, FilterValue>; sheet: boolean }) {
    const t = useTranslator();
    const active = Object.keys(values).length;
    return (
        <Button variant="outline" {...props}>
            <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
            {sheet && active > 0 ? t('table.filters.count', { count: active }) : t('table.filters.label')}
            {!sheet && active > 0 && (
                <Badge variant="secondary" className="h-5 min-w-5 px-1">
                    <span aria-hidden="true">{active}</span>
                    <span className="sr-only">{t('table.filters.active', { count: active })}</span>
                </Badge>
            )}
        </Button>
    );
}

type FormProps = FiltersProps & {
    /** Whether a change waits for Apply, which then runs one list query for every change. */
    deferred: boolean;
    /** The columns of the filters that no part of `filtersFormSchema` lays out, without `filtersFormColumns`. */
    defaultColumns: Breakpoints<number>;
    /** Called once Apply visits the list, as a dropdown closes then. */
    onApplied?: () => void;
};

/**
 * The filters form: the filters that show, laid out by the table's `filtersFormSchema` and columns, an "Add filter"
 * menu for the others once one is always on, and with deferred filters, an Apply button that counts the changes it
 * applies. A live form applies each change as it comes, after the user stops writing a rule or a form's field.
 */
export function FiltersForm({
    table,
    values,
    labels,
    optionsUrl,
    onApply,
    deferred,
    defaultColumns,
    onApplied,
}: FormProps) {
    const t = useTranslator();
    const [draft, setDraft] = useState(values);
    const [added, setAdded] = useState<string[]>([]);
    const applied = JSON.stringify(values);
    const [seen, setSeen] = useState(applied);
    if (applied !== seen) {
        setSeen(applied);
        setDraft(values);
    }
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    useEffect(() => () => clearTimeout(timer.current), []);

    const change = (filter: Filter, value: FilterValue | undefined) => {
        const next = { ...draft };
        if (value === undefined) delete next[filter.name];
        else next[filter.name] = value;
        setDraft(next);
        if (deferred) return;
        clearTimeout(timer.current);
        if (isWritten(filter)) timer.current = setTimeout(() => onApply(next), WRITING_DELAY);
        else onApply(next);
    };
    const shown = shownFilters(table.filters, draft, added);
    const addable = table.filters.filter((filter) => !shown.includes(filter));
    const changes = changedFilters(values, draft);
    const maxHeight = table.filtersFormMaxHeight ?? undefined;
    const control = (filter: Filter) => (
        <FilterControl
            key={filter.name}
            filter={filter}
            value={draft[filter.name]}
            onChange={(value) => change(filter, value)}
            labels={labels[filter.name] ?? {}}
            optionsUrl={optionsUrl}
        />
    );

    return (
        <form
            noValidate
            className="flex flex-col gap-3"
            onSubmit={(event) => {
                event.preventDefault();
                clearTimeout(timer.current);
                onApply(draft);
                onApplied?.();
            }}
        >
            <div className={cn('flex flex-col gap-4', maxHeight && 'overflow-y-auto')} style={{ maxHeight }}>
                {filtersFormParts(shown, table.filtersFormSchema).map(({ part, filters }, index) => {
                    const grid = (columns: Breakpoints<number>) => (
                        <GridLayout columns={gridColumns(columns)} className="gap-x-4 gap-y-3">
                            {filters.map(control)}
                        </GridLayout>
                    );
                    if (!part) return <div key={index}>{grid(table.filtersFormColumns ?? defaultColumns)}</div>;
                    if (part.kind === 'grid') return <div key={index}>{grid(part.columns)}</div>;
                    return (
                        <FiltersSection key={index} section={part}>
                            {grid(part.columns ?? table.filtersFormColumns ?? defaultColumns)}
                        </FiltersSection>
                    );
                })}
            </div>
            {(addable.length > 0 || deferred) && (
                <div className="flex flex-wrap items-center gap-2">
                    {addable.length > 0 && (
                        <Suspense fallback={<Skeleton aria-hidden="true" className="h-(--control-h-sm) w-28" />}>
                            <AddFilterMenu filters={addable} onAdd={(name) => setAdded([...added, name])} />
                        </Suspense>
                    )}
                    {deferred && (
                        <Button type="submit" size="sm" className="ms-auto" disabled={changes === 0}>
                            {t('table.filters.apply')}
                            {changes > 0 && (
                                <Badge variant="secondary" className="h-5 min-w-5 px-1">
                                    <span aria-hidden="true">{changes}</span>
                                    <span className="sr-only">{t('table.filters.changes', { count: changes })}</span>
                                </Badge>
                            )}
                        </Button>
                    )}
                </div>
            )}
        </form>
    );
}

/** Whether the user writes the filter's value, as a rule or a form's field, so that a live list waits for them. */
function isWritten(filter: Filter) {
    return filter.component === 'QueryBuilder' || (filter.component === 'QueryFilter' && filter.form !== undefined);
}

/** A section of the filters form: its heading and description above its filters, which it may collapse. */
function FiltersSection({ section, children }: { section: FiltersFormSection; children: ReactNode }) {
    const heading = useId();
    const title = (
        <span id={heading} className="text-sm font-medium">
            {section.heading}
        </span>
    );
    const description = section.description && <p className="text-sm text-muted-foreground">{section.description}</p>;
    if (!section.collapsible)
        return (
            <section aria-labelledby={heading} className="flex flex-col gap-2">
                {title}
                {description}
                {children}
            </section>
        );
    return (
        <section aria-labelledby={heading}>
            <Collapsible defaultOpen className="flex flex-col gap-2">
                <CollapsibleTrigger
                    render={<Button type="button" variant="ghost" size="sm" className="group -ms-2 self-start" />}
                >
                    {title}
                    <ChevronDownIcon className="transition-transform group-data-closed:-rotate-90" />
                </CollapsibleTrigger>
                <CollapsibleContent keepMounted className="flex flex-col gap-2">
                    {description}
                    {children}
                </CollapsibleContent>
            </Collapsible>
        </section>
    );
}

/** A filter's label above its control, which it names. A checkbox or a switch has its label beside it instead. */
function FilterControl(props: Omit<FilterProps, 'labelId'>) {
    const labelId = useId();
    const { filter } = props;
    const control = filterControl({ ...props, labelId });
    if (!control) return null;
    if (filter.component === 'QueryFilter' && filter.form === undefined)
        return <div className="flex flex-col justify-end">{control}</div>;
    return (
        <div className={cn('flex min-w-0 flex-col gap-1.5', filter.component === 'QueryBuilder' && 'col-span-full')}>
            <span id={labelId} className="text-sm font-medium">
                {filter.label}
            </span>
            {control}
        </div>
    );
}

function filterControl(props: FilterProps) {
    switch (props.filter.component) {
        case 'TernaryFilter':
            return <TernaryFilter {...props} />;
        case 'SelectFilter':
            return <SelectFilter {...props} />;
        case 'QueryFilter':
            if (props.filter.form === undefined) return <QueryFilter {...props} />;
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-(--control-h) w-full" />}>
                    <FormFilter {...props} />
                </Suspense>
            );
        case 'QueryBuilder':
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-24 w-full" />}>
                    <QueryBuilderFilter {...props} />
                </Suspense>
            );
        case 'DateFilter':
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-(--control-h) w-full" />}>
                    <DateFilter {...props} />
                </Suspense>
            );
        default:
            return null;
    }
}
