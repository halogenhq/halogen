import {
    sameJson,
    colorClass,
    type CustomFilterProps,
    type ResponsiveCount,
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
    isBuiltinFilter,
    isCollapsible,
    isCustomFilter,
    shownFilters,
    type FilterLabels,
    type FilterOf,
} from '@halogenhq/core/filters';
import { gridColumns } from '@halogenhq/core/grid';
import { ChevronDownIcon, FilterIcon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type ReactNode, type Ref } from 'react';
import { Suspense } from '@/components/suspense';
import { controlSurface, disclosureToggle, outlineDisclosureToggle } from '@/components/fields/control-state';
import { GridLayout } from '@/components/fields/grid';
import type { FilterProps } from '@/components/filters/filter-select';
import type { FormQueryFilter } from '@/components/filters/form-filter';
import { QueryFilter } from '@/components/filters/query-filter';
import { SelectFilter } from '@/components/filters/select-filter';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import { HostComponent } from '@/components/host-component';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// The controls that only some lists draw load with the first list that has one: the date filter's calendar, the
// query builder, a custom filter's form and the "Add filter" menu.
const DateFilter = lazyExport(() => import('@/components/filters/date-filter'), 'DateFilter');
const QueryBuilderFilter = lazyExport(() => import('@/components/filters/query-builder'), 'QueryBuilderFilter');
const FormFilter = lazyExport(() => import('@/components/filters/form-filter'), 'FormFilter');
const AddFilterMenu = lazyExport(() => import('@/components/filters/add-filter-menu'), 'AddFilterMenu');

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
    // The `filter[..]` values that the list applied, by filter name.
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    // A relationship filter searches its options under it.
    optionsUrl: string;
    onApply: (values: Record<string, FilterValue>) => void;
    onReset: () => void;
};

// How long, in milliseconds, a live list waits for the user to stop writing a rule or a form's field.
const WRITING_DELAY = 500;

export function FiltersPanel(props: FiltersProps) {
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const form = (
        <div role="group" aria-label={t('table.filters.label')}>
            <FiltersForm {...props} deferred={defersFilters(props.table, props.layout)} />
        </div>
    );
    if (!isCollapsible(props.layout)) return form;
    return (
        <Collapsible open={open} onOpenChange={setOpen} className="flex flex-col gap-3">
            <CollapsibleTrigger
                render={
                    <Button
                        variant="outline"
                        className={cn('h-control self-start', controlSurface, outlineDisclosureToggle)}
                    />
                }
            >
                <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
                {open ? t('table.filters.hide') : t('table.filters.show')}
            </CollapsibleTrigger>
            <CollapsibleContent keepMounted>{form}</CollapsibleContent>
        </Collapsible>
    );
}

type FormProps = FiltersProps & {
    // A change waits for Apply, which then runs one list query for every change.
    deferred: boolean;
    onApplied?: () => void;
    ref?: Ref<HTMLFormElement>;
};

export function FiltersForm({ table, values, labels, optionsUrl, onApply, deferred, onApplied, ref }: FormProps) {
    const t = useTranslator();
    const [draft, setDraft] = useState(values);
    const [added, setAdded] = useState<string[]>([]);
    const [seen, setSeen] = useState(values);
    if (!sameJson(values, seen)) {
        setSeen(values);
        setDraft(values);
    }
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    useEffect(() => () => clearTimeout(timer.current), []);
    // What the list filters by, or is about to.
    const applied = useRef(values);
    useEffect(() => {
        applied.current = values;
    }, [values]);
    const apply = (next: Record<string, FilterValue>) => {
        clearTimeout(timer.current);
        if (changedFilters(applied.current, next) === 0) return;
        applied.current = next;
        onApply(next);
    };

    const change = (filter: Filter, value: FilterValue | undefined) => {
        const next = { ...draft };
        if (value === undefined) delete next[filter.name];
        else next[filter.name] = value;
        setDraft(next);
        if (deferred) return;
        clearTimeout(timer.current);
        if (isWritten(filter)) timer.current = setTimeout(() => apply(next), WRITING_DELAY);
        else apply(next);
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
            ref={ref}
            noValidate
            className="flex flex-col gap-3"
            onSubmit={(event) => {
                event.preventDefault();
                apply(draft);
                onApplied?.();
            }}
        >
            <div className={cn('flex flex-col gap-4', maxHeight && '-m-1 overflow-y-auto p-1')} style={{ maxHeight }}>
                {filtersFormParts(shown, table.filtersFormSchema).map(({ part, filters }, index) => {
                    const grid = (columns: ResponsiveCount) => (
                        <GridLayout columns={gridColumns(columns)} className="gap-x-4 gap-y-3">
                            {filters.map(control)}
                        </GridLayout>
                    );
                    if (!part) return <div key={index}>{grid(table.filtersFormColumns)}</div>;
                    if (part.kind === 'grid') return <div key={index}>{grid(part.columns)}</div>;
                    return (
                        <FiltersSection key={index} section={part}>
                            {grid(part.columns ?? table.filtersFormColumns)}
                        </FiltersSection>
                    );
                })}
            </div>
            {(addable.length > 0 || deferred) && (
                <div
                    className={cn(
                        'flex flex-wrap items-center gap-2',
                        // A sidebar scrolls on its own, with Apply always in reach.
                        deferred && 'in-[aside]:sticky in-[aside]:bottom-0 in-[aside]:bg-background in-[aside]:py-2',
                    )}
                >
                    {addable.length > 0 && (
                        <Suspense fallback={<Skeleton aria-hidden="true" className="h-control-sm w-28" />}>
                            <AddFilterMenu
                                filters={addable}
                                onAdd={(name) => setAdded([...added, name])}
                                trigger={
                                    <Button
                                        type="button"
                                        variant="outline"
                                        size="sm"
                                        className={cn('h-control-sm', controlSurface)}
                                    />
                                }
                            />
                        </Suspense>
                    )}
                    {deferred && (
                        <Button
                            type="submit"
                            size="sm"
                            className={cn('h-control-sm ms-auto', colorClass('primary', 'solid'))}
                        >
                            {t('table.filters.apply')}
                            {changes > 0 && (
                                <span className={cn('status-badge', colorClass('gray', 'subtle'))}>
                                    <span aria-hidden="true">{changes}</span>
                                    <span className="sr-only">{t('table.filters.changes', { count: changes })}</span>
                                </span>
                            )}
                        </Button>
                    )}
                </div>
            )}
        </form>
    );
}

// A live list waits for the user to stop writing a rule or a form's field.
function isWritten(filter: Filter) {
    if (!isBuiltinFilter(filter)) return false;
    return filter.component === 'QueryBuilder' || (filter.component === 'QueryFilter' && hasForm(filter));
}

function hasForm(filter: FilterOf<'QueryFilter'>): filter is FormQueryFilter {
    return filter.form !== undefined;
}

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
                    render={
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            className={cn('group -ms-2 self-start', disclosureToggle)}
                        />
                    }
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

// A checkbox or a switch has its label beside it instead of above.
function FilterControl(props: Omit<FilterProps, 'labelId'>) {
    const labelId = useId();
    const { filter } = props;
    const control = filterControl({ ...props, labelId });
    if (!control) return null;
    if (isBuiltinFilter(filter) && filter.component === 'QueryFilter' && !hasForm(filter))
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

function filterControl(props: FilterProps & { labelId: string }) {
    const { filter } = props;
    if (!isBuiltinFilter(filter)) {
        if (!isCustomFilter(filter)) return null;
        return (
            <HostComponent<CustomFilterProps>
                name={filter.component}
                props={{ filter, value: props.value, onChange: props.onChange, labelId: props.labelId }}
                fallback={<Skeleton aria-hidden="true" className="h-control w-full" />}
            />
        );
    }
    switch (filter.component) {
        case 'TernaryFilter':
        case 'TrashedFilter':
            return <TernaryFilter {...props} filter={filter} />;
        case 'SelectFilter':
            return <SelectFilter {...props} filter={filter} />;
        case 'QueryFilter':
            if (!hasForm(filter)) return <QueryFilter {...props} filter={filter} />;
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-control w-full" />}>
                    <FormFilter {...props} filter={filter} />
                </Suspense>
            );
        case 'QueryBuilder':
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-24 w-full" />}>
                    <QueryBuilderFilter {...props} filter={filter} />
                </Suspense>
            );
        case 'DateFilter':
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-control w-full" />}>
                    <DateFilter {...props} filter={filter} />
                </Suspense>
            );
    }
}
