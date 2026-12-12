import type { Alignment, Column, ColumnLayout, ContainerSize, ResourceRecord, ResponsiveCount } from '@halogenhq/core';
import { use, useState, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import { DataCell, RowsContext, SelectRowCheckbox } from '@/components/data-table-cells';
import * as grid from '@/components/fields/grid';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** A split lays its parts side by side once its card is as wide as its container size, and stacks them below it. */
const SPLIT_FROM: Record<ContainerSize, string> = {
    xs: 'flex-col @xs:flex-row @xs:items-center',
    sm: 'flex-col @sm:flex-row @sm:items-center',
    md: 'flex-col @md:flex-row @md:items-center',
    lg: 'flex-col @lg:flex-row @lg:items-center',
    xl: 'flex-col @xl:flex-row @xl:items-center',
    '2xl': 'flex-col @2xl:flex-row @2xl:items-center',
    '3xl': 'flex-col @3xl:flex-row @3xl:items-center',
    '4xl': 'flex-col @4xl:flex-row @4xl:items-center',
    '5xl': 'flex-col @5xl:flex-row @5xl:items-center',
    '6xl': 'flex-col @6xl:flex-row @6xl:items-center',
    '7xl': 'flex-col @7xl:flex-row @7xl:items-center',
};

const STACK_ALIGNMENTS: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};

/** One column at every width, unless the table sets a grid. */
const ONE_COLUMN: ResponsiveCount = { default: 1 };

type Props = {
    /** The list's name, for assistive technology. */
    label: string;
    records: ResourceRecord[];
    recordKey: (record: ResourceRecord) => string;
    /** The columns that the viewer shows, in their order. */
    columns: Column[];
    /** The table's columns layout, which lays each card out; without one, its columns take their places on the card. */
    layout: ColumnLayout[];
    /** How many cards sit side by side at each size of the list's container. */
    grid?: ResponsiveCount | null;
    /** The column that names each record, which titles a card whose columns name no title. */
    linkColumn: string | undefined;
    loading: boolean;
};

/** A column's cell of `record` on its card, which a `truncate` text cell keeps to one line. */
function cell(column: Column, record: ResourceRecord, truncate?: boolean) {
    return <DataCell column={column} value={record[column.name]} record={record} truncate={truncate} />;
}

/**
 * The records as cards rather than rows: on a phone, where a row of every column would scroll sideways, or at every
 * width for a table with a columns layout, in the table's content grid. A card leads with the record's selection and
 * ends its first line with its expansion's toggle and its actions, and shows its columns as its layout arranges them or
 * else by the places that the columns take on it, compact enough for a phone to show several records at once, with its
 * expansion below them. The actions float at the end of the first line, so the lines below take the card's width. A click on it does what a click on its row would, and it takes its row's
 * tint and selection from the list (`RowsContext`). Each card is a container, whose own width splits its layout's
 * parts and labels its actions.
 */
export function DataTableCards(props: Props) {
    const { label, records, recordKey, columns, layout, linkColumn, loading } = props;
    const rows = use(RowsContext)!;
    const byName = new Map(columns.map((column) => [column.name, column]));
    const tracks = grid.gridColumns(props.grid ?? ONE_COLUMN);
    return (
        <grid.GridLayout
            columns={tracks}
            role="list"
            aria-label={label}
            aria-busy={loading}
            className={cn('gap-2', loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
        >
            {records.map((record) => {
                const key = recordKey(record);
                const row = rows.row(record);
                const click = (event: ReactMouseEvent<HTMLLIElement>) =>
                    rows.click(event, record, () => row?.toggleSelected());
                return (
                    <li
                        key={key}
                        data-record-row=""
                        data-state={row?.getIsSelected() ? 'selected' : undefined}
                        onMouseDown={click}
                        onMouseUp={click}
                        onClick={click}
                        className={cn(
                            '@container flex min-w-0 flex-col gap-2 rounded-lg border bg-background px-3 py-2.5 text-sm transition-colors duration-(--duration-fast) has-[[data-row-link]]:cursor-pointer has-[[data-loading]]:bg-primary-subtle data-[state=selected]:bg-primary-subtle',
                            rows.tint(record, 0),
                            rows.clicks(record, !!row?.getCanSelect()) && 'cursor-pointer',
                        )}
                    >
                        <div className="flex min-w-0 items-start gap-2">
                            {row?.getCanSelect() ? <SelectRowCheckbox row={row} /> : null}
                            <div className="min-w-0 flex-1 flow-root">
                                <div className="float-end -my-1 ms-2 flex items-center gap-1 empty:hidden">
                                    {rows.expands && rows.expandToggle(record)}
                                    {rows.actions(record)}
                                </div>
                                {/* Blocks rather than a flex column, which would keep beside the actions all the way down. */}
                                <div className="space-y-1">
                                    {layout.length > 0 ? (
                                        layout.map((part, index) => (
                                            <Part key={index} part={part} columns={byName} record={record} />
                                        ))
                                    ) : (
                                        <Placed columns={columns} linkColumn={linkColumn} record={record} />
                                    )}
                                </div>
                            </div>
                        </div>
                        {rows.expansion(record, key)}
                    </li>
                );
            })}
        </grid.GridLayout>
    );
}

/**
 * A card by the places that its columns take: the title, which breaks a word too long for the card, such as an
 * uploaded file's name, with its own description on one line, beside the badge, which moves under the title rather
 * than narrow it; then the description on one line, and the meta on lines of label and value pairs on one baseline,
 * each value cut to its line. A column without a place stays off the card, but the one that names the record, which
 * titles a card whose columns name no title, and the one that holds the record's link, which shows among the meta.
 */
function Placed({
    columns,
    linkColumn,
    record,
}: {
    columns: Column[];
    linkColumn: string | undefined;
    record: ResourceRecord;
}) {
    const recordLink = use(RowsContext)!.linkColumn(record);
    const title = columns.find((column) => column.card === 'title') ?? columns.find(({ name }) => name === linkColumn);
    // A card's only column titles it, and takes no second place beside or under itself.
    const badge = columns.find((column) => column !== title && column.card === 'badge');
    const description = columns.find((column) => column !== title && column.card === 'description');
    const meta = columns.filter(
        (column) => column !== title && (column.card === 'meta' || (column.name === recordLink && !column.card)),
    );
    return (
        <>
            {(title || badge) && (
                <div className="flex min-w-0 flex-wrap items-start gap-x-2 gap-y-1">
                    {title && (
                        // A word longer than the card breaks at its edge: the cell's inline boxes keep to the title's
                        // width rather than to their longest word.
                        <div
                            data-column={title.name}
                            className="min-w-0 grow basis-48 font-medium wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_[data-cell-description]]:line-clamp-1"
                        >
                            {cell(title, record)}
                        </div>
                    )}
                    {badge && (
                        <div data-column={badge.name} className="ms-auto shrink-0">
                            <span className="sr-only">{badge.label}: </span>
                            {cell(badge, record)}
                        </div>
                    )}
                </div>
            )}
            {description && (
                <div data-column={description.name} className="flex min-w-0 text-muted-foreground">
                    <span className="sr-only">{description.label}: </span>
                    {cell(description, record, true)}
                </div>
            )}
            {meta.length > 0 && (
                <dl className="flex min-w-0 flex-wrap items-baseline gap-x-3 gap-y-0.5 text-small">
                    {meta.map((column) => (
                        <div key={column.name} className="flex max-w-full min-w-0 items-baseline gap-1">
                            <dt className="shrink-0 text-muted-foreground">{column.label}</dt>
                            {/* The value cuts its own text, so a tooltip's trigger in it keeps its hit area. */}
                            <dd data-column={column.name} className="flex min-w-0">
                                {cell(column, record, true)}
                            </dd>
                        </div>
                    ))}
                </dl>
            )}
        </>
    );
}

type PartProps = {
    part: ColumnLayout;
    columns: Map<string, Column>;
    record: ResourceRecord;
};

/**
 * A part of a card's layout: a column's value, named for assistive technology, or a split, a stack or a panel of
 * parts.
 */
function Part({ part, columns, record }: PartProps) {
    const parts = (components: ColumnLayout[], className?: (part: ColumnLayout) => string | undefined) =>
        components.map((component, index) => (
            <div key={index} className={cn('min-w-0', className?.(component))}>
                <Part part={component} columns={columns} record={record} />
            </div>
        ));
    switch (part.type) {
        case 'column': {
            const column = columns.get(part.name);
            if (!column) return null;
            return (
                <div data-column={column.name} className="min-w-0">
                    <span className="sr-only">{column.label}: </span>
                    {cell(column, record)}
                </div>
            );
        }
        case 'split':
            // A column that grows, a stack or a panel takes the room that the other parts leave.
            return (
                <div className={cn('flex gap-3', part.from ? SPLIT_FROM[part.from] : 'flex-row items-center')}>
                    {parts(part.components, (component) =>
                        component.type !== 'column' || columns.get(component.name)?.grow ? 'flex-1' : 'shrink-0',
                    )}
                </div>
            );
        case 'stack':
            return (
                <div className={cn('flex flex-col gap-1', STACK_ALIGNMENTS[part.alignment ?? 'start'])}>
                    {parts(part.components)}
                </div>
            );
        case 'panel':
            return (
                <CardPanel collapsible={part.collapsible === true} collapsed={part.collapsed === true}>
                    {parts(part.components)}
                </CardPanel>
            );
    }
}

/** A panel of a card's parts on a surface of its own, which a collapsible panel shows and hides behind a button. */
function CardPanel({
    collapsible,
    collapsed,
    children,
}: {
    collapsible: boolean;
    collapsed: boolean;
    children: ReactNode;
}) {
    const t = useTranslator();
    const [open, setOpen] = useState(!collapsed);
    const surface = 'flex flex-col gap-2 rounded-md bg-muted p-3';
    if (!collapsible) return <div className={surface}>{children}</div>;
    return (
        <Collapsible open={open} onOpenChange={setOpen} className="flex flex-col items-start gap-2">
            <CollapsibleTrigger render={<Button type="button" variant="ghost" size="sm" className="-ms-2" />}>
                {t(open ? 'table.panel.hide' : 'table.panel.show')}
            </CollapsibleTrigger>
            <CollapsibleContent className={cn(surface, 'w-full')}>{children}</CollapsibleContent>
        </Collapsible>
    );
}
