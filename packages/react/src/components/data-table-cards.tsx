import type {
    Alignment,
    Column,
    ColumnLayout,
    ContainerSize,
    ResourceRecord,
    Responsive,
    SortLevel,
} from '@halogenhq/core';
import { levelParam } from '@halogenhq/core/table';
import { cn } from 'cn';
import { useState, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import * as grid from '@/components/fields/grid';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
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
const ONE_COLUMN: Responsive<number> = { default: 1 };

type Props = {
    /** The list's name, for assistive technology. */
    label: string;
    records: ResourceRecord[];
    recordKey: (record: ResourceRecord) => string;
    /** The columns that the viewer shows, in their order. */
    columns: Column[];
    /** The table's columns layout, which lays each card out; without one, a card lists its columns' labels and values. */
    layout: ColumnLayout[];
    /** How many cards sit side by side at each size of the list's container. */
    grid?: Responsive<number> | null;
    /** The column that names each record, which holds its link and leads a card without a layout. */
    linkColumn: string | undefined;
    cell: (column: Column, record: ResourceRecord) => ReactNode;
    /** The card's selection checkbox, if it may be selected. */
    leading: (record: ResourceRecord) => ReactNode;
    /** The card's actions, at its end. */
    trailing: (record: ResourceRecord) => ReactNode;
    /** What the card shows below its columns, such as its expansion. */
    below: (record: ResourceRecord) => ReactNode;
    /** The attributes of the card of `record`, such as its selection's state and its color's tint. */
    cardProps: (record: ResourceRecord) => { 'data-state'?: string; className?: string };
    onClick: (event: ReactMouseEvent<HTMLLIElement>, record: ResourceRecord) => void;
    loading: boolean;
};

/**
 * The records as cards rather than rows: on a phone, where a row of every column would scroll sideways, or at every
 * width for a table with a columns layout, in the table's content grid. A card holds the record's selection, its
 * columns, as its layout arranges them or else by the places that the columns take on it, and its actions, and a click
 * on it does what a click on its row would. Each card is a container, whose own width splits its layout's parts.
 */
export function DataTableCards(props: Props) {
    const { label, records, recordKey, columns, layout, linkColumn, loading } = props;
    const byName = new Map(columns.map((column) => [column.name, column]));
    const tracks = grid.gridColumns(props.grid ?? ONE_COLUMN);
    return (
        <grid.GridLayout
            columns={tracks}
            role="list"
            aria-label={label}
            aria-busy={loading}
            className={cn('gap-3', loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
        >
            {records.map((record) => {
                const { className, ...attributes } = props.cardProps(record);
                const title = linkColumn ? byName.get(linkColumn) : undefined;
                return (
                    <li
                        key={recordKey(record)}
                        data-record-row=""
                        {...attributes}
                        onMouseDown={(event) => props.onClick(event, record)}
                        onMouseUp={(event) => props.onClick(event, record)}
                        onClick={(event) => props.onClick(event, record)}
                        className={cn(
                            '@container flex min-w-0 flex-col gap-3 rounded-lg border bg-background p-3 text-sm transition-colors duration-(--duration-fast) has-[[data-row-link]]:cursor-pointer has-[[data-loading]]:bg-primary-subtle data-[state=selected]:bg-primary-subtle',
                            className,
                        )}
                    >
                        <div className="flex min-w-0 items-start gap-3">
                            {props.leading(record)}
                            <div className="flex min-w-0 flex-1 flex-col gap-2">
                                {layout.length > 0 ? (
                                    layout.map((part, index) => (
                                        <Part
                                            key={index}
                                            part={part}
                                            columns={byName}
                                            record={record}
                                            cell={props.cell}
                                        />
                                    ))
                                ) : columns.some((column) => column.card) ? (
                                    <Placed
                                        columns={columns}
                                        linkColumn={linkColumn}
                                        record={record}
                                        cell={props.cell}
                                    />
                                ) : (
                                    <>
                                        {title && (
                                            <div data-column={title.name} className="min-w-0 font-medium">
                                                {props.cell(title, record)}
                                            </div>
                                        )}
                                        <dl className="grid grid-cols-[minmax(0,auto)_minmax(0,1fr)] gap-x-3 gap-y-1.5">
                                            {columns
                                                .filter((column) => column !== title)
                                                .map((column) => (
                                                    <div key={column.name} className="contents">
                                                        <dt className="text-muted-foreground">{column.label}</dt>
                                                        <dd data-column={column.name} className="min-w-0 break-words">
                                                            {props.cell(column, record)}
                                                        </dd>
                                                    </div>
                                                ))}
                                        </dl>
                                    </>
                                )}
                            </div>
                        </div>
                        <div className="flex items-center justify-end gap-2 empty:hidden">{props.trailing(record)}</div>
                        {props.below(record)}
                    </li>
                );
            })}
        </grid.GridLayout>
    );
}

/**
 * A card by the places that its columns take: the title, beside the badge, then the description, and the meta as
 * label and value pairs. A column without a place stays off the card, but the one that holds the record's link, which
 * shows among the meta when another column is the title.
 */
function Placed({
    columns,
    linkColumn,
    record,
    cell,
}: {
    columns: Column[];
    linkColumn: string | undefined;
    record: ResourceRecord;
    cell: (column: Column, record: ResourceRecord) => ReactNode;
}) {
    const title = columns.find((column) => column.card === 'title') ?? columns.find(({ name }) => name === linkColumn);
    const badge = columns.find((column) => column.card === 'badge');
    const description = columns.find((column) => column.card === 'description');
    const meta = columns.filter(
        (column) => column !== title && (column.card === 'meta' || (column.name === linkColumn && !column.card)),
    );
    return (
        <>
            {(title || badge) && (
                <div className="flex min-w-0 items-start gap-2">
                    {title && (
                        <div data-column={title.name} className="min-w-0 flex-1 font-medium">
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
                <div data-column={description.name} className="min-w-0 text-muted-foreground">
                    <span className="sr-only">{description.label}: </span>
                    {cell(description, record)}
                </div>
            )}
            {meta.length > 0 && (
                <dl className="grid grid-cols-[minmax(0,auto)_minmax(0,1fr)] gap-x-3 gap-y-1.5">
                    {meta.map((column) => (
                        <div key={column.name} className="contents">
                            <dt className="text-muted-foreground">{column.label}</dt>
                            <dd data-column={column.name} className="min-w-0 break-words">
                                {cell(column, record)}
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
    cell: (column: Column, record: ResourceRecord) => ReactNode;
};

/**
 * A part of a card's layout: a column's value, named for assistive technology, or a split, a stack or a panel of
 * parts.
 */
function Part({ part, columns, record, cell }: PartProps) {
    const parts = (components: ColumnLayout[], className?: (part: ColumnLayout) => string | undefined) =>
        components.map((component, index) => (
            <div key={index} className={cn('min-w-0', className?.(component))}>
                <Part part={component} columns={columns} record={record} cell={cell} />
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

type SortProps = {
    columns: Column[];
    /** The levels that the list is sorted by, in turn. */
    sort: SortLevel[];
    /** Whether the list has a default sort, which a list that the user stops sorting goes back to. */
    hasDefault: boolean;
    /** Sorts by `sort`, as the query string writes it (`-name` descending), or by default. */
    onChange: (sort: string | undefined) => void;
};

/**
 * What sorts a list of cards, which has no headers to sort by: each sortable column, ascending or descending. A sort of
 * several levels shows none of them.
 */
export function CardsSort({ columns, sort, hasDefault, onChange }: SortProps) {
    const t = useTranslator();
    const sortable = columns.filter((column) => column.sortable);
    if (sortable.length === 0) return null;
    const items = [
        ...(hasDefault ? [] : [{ value: '', label: t('table.sort.default') }]),
        ...sortable.flatMap((column) => [
            { value: column.name, label: t('table.sort.ascending', { label: column.label }) },
            { value: `-${column.name}`, label: t('table.sort.descending', { label: column.label }) },
        ]),
    ];
    const value = sort.length === 1 ? levelParam(sort[0]) : '';
    return (
        <Select items={items} value={value} onValueChange={(next) => onChange(next || undefined)}>
            <SelectTrigger aria-label={t('table.sort.label')} className="w-full sm:w-auto">
                <SelectValue placeholder={t('table.sort.label')} />
            </SelectTrigger>
            <SelectContent>
                {items.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                        {item.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}
