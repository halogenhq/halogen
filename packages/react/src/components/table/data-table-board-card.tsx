import { cellState, type Column, type ResourceRecord } from '@halogenhq/core';
import { formatDate, formatDay } from '@halogenhq/core/formatted-date';
import { memo, use, type ReactNode } from 'react';
import { forValue } from '@/components/columns/color';
import { isBlank } from '@/components/columns/placeholder';
import { Tip } from '@/components/patterns/tip';
import { CardBox, cardCell, cardImage, CardImage, placesOf, WITHOUT_TEXT } from '@/components/table/data-table-cards';
import { RowsContext, sameRow, SelectRowCheckbox, type RowState } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

type PlainColumn = Extract<Column, { component: 'TextColumn' }>;

type Props = {
    state: RowState;
    // Of what describes the card, which a screen reader reads after its name.
    factsId: string;
    columns: Column[];
    // Titles a card whose columns name no title.
    linkColumn: string | undefined;
    // The same functions on each render keep the card as it is.
    menu: (state: RowState) => ReactNode;
    handle: (state: RowState) => ReactNode;
};

// The corner at the end of the facts' line, whose room the line keeps. A mouse finds the checkbox there and drags the
// whole card, the keyboard finds the handle, and a finger has the handle until it selects cards.
const CHECKBOX =
    'absolute end-2.5 bottom-3 flex transition-opacity duration-100 pointer-coarse:hidden pointer-coarse:group-data-selecting/board:flex pointer-fine:opacity-0 pointer-fine:group-hover/card:opacity-100 pointer-fine:focus-within:opacity-100 pointer-fine:group-data-selecting/board:opacity-100';

const HANDLE =
    'absolute end-1.5 bottom-2 z-1 flex rounded-md bg-card pointer-coarse:group-data-selecting/board:hidden pointer-fine:not-focus-within:pointer-events-none pointer-fine:not-focus-within:opacity-0';

// A card as narrow as a board's column: its title with the menu at the end of the first line, then one line for each
// of the description and the facts, 24 px apart.
export const BoardCard = memo(
    function BoardCard({ state, factsId, columns, linkColumn, menu, handle }: Props) {
        const rows = use(RowsContext)!;
        const { record } = state;
        const { title, badge, description, meta } = placesOf(columns, linkColumn, rows.linkColumns, record);
        const image = cardImage(columns, linkColumn);
        const hooks = rows.hooks(state);
        const kinds = columns.filter((column) => column.card === 'meta').map(kindOf);
        const isLabelled = (column: Column) => {
            const kind = kindOf(column);
            return (
                kind === null ||
                typeof record[column.name] === 'boolean' ||
                kinds.filter((other) => other === kind).length > 1
            );
        };
        return (
            <CardBox state={state} isCell className="flex-col flex-nowrap items-stretch gap-1 bg-card">
                <div className="flex min-w-0 items-start gap-2">
                    {image && <CardImage column={image} value={record[image.name]} />}
                    {title && (
                        <div
                            data-column={title.name}
                            className="flex min-w-0 flex-1 font-medium wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_[data-cell-description]]:mt-1 [&_[data-cell-description]]:truncate [&_[data-cell-description]]:leading-5"
                        >
                            {cardCell(title, record)}
                        </div>
                    )}
                    <div className="-my-0.5 ms-auto -me-1.5 flex shrink-0">{menu(state)}</div>
                </div>
                <div id={factsId} className="contents">
                    {description && (
                        <div data-column={description.name} className="flex min-w-0 text-muted-foreground">
                            <span className="sr-only">{description.label}: </span>
                            {cardCell(description, record, { truncate: true })}
                        </div>
                    )}
                    <div className="flex min-h-5 min-w-0 pe-6">
                        {(badge || meta.length > 0) && (
                            <dl className="flex min-w-0 flex-wrap items-baseline gap-x-3 gap-y-1 text-xs leading-5 [&_a]:-my-1 [&_a]:min-h-6">
                                {[...(badge ? [badge] : []), ...meta].map((column) => (
                                    <Fact
                                        key={column.name}
                                        column={column}
                                        record={record}
                                        labelled={column !== badge && isLabelled(column)}
                                    />
                                ))}
                            </dl>
                        )}
                    </div>
                </div>
                {(rows.expands || hooks) && (
                    <div className="flex items-center justify-end gap-1">
                        {hooks}
                        {rows.expands && rows.expandToggle(state, true)}
                    </div>
                )}
                {rows.expansion(state)}
                <div className={CHECKBOX}>
                    <SelectRowCheckbox />
                </div>
                <div className={cn(HANDLE, 'empty:hidden')}>{handle(state)}</div>
            </CardBox>
        );
    },
    (previous, next) =>
        previous.columns === next.columns &&
        previous.linkColumn === next.linkColumn &&
        previous.menu === next.menu &&
        previous.handle === next.handle &&
        sameRow(previous.state, next.state),
);

// What a value says of itself, so that two of a kind on a card need their labels, and `null` for one that says nothing
// alone, such as a bare number.
function kindOf(column: Column): string | null {
    if (WITHOUT_TEXT.has(column.component)) return null;
    if (column.component !== 'TextColumn') return column.component === 'SelectColumn' ? 'text' : null;
    const { format, numeric, prefix, suffix } = column as PlainColumn;
    if (format) return 'date';
    if (!numeric) return 'text';
    return numeric.currency || prefix || suffix ? 'number' : null;
}

function Fact({ column, record, labelled }: { column: Column; record: ResourceRecord; labelled: boolean }) {
    const own = cellState(record, column.name);
    const value = record[column.name];
    const day = !isBlank(value) && isPlainDate(column) && !own?.url && typeof value === 'string' && (
        <Day column={column} value={value} labelled={labelled} />
    );
    const shown = day || cardCell(column, record, { truncate: true });
    const tip = !labelled && !day && !own?.peek && !own?.tooltip && tipOf(column, value);
    return (
        <div
            className={cn(
                'flex max-w-full min-w-0 gap-1',
                WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
            )}
        >
            <dt className={labelled ? 'shrink-0 text-muted-foreground' : 'sr-only'}>{column.label}</dt>
            <dd data-column={column.name} className="flex min-w-0">
                {tip ? (
                    <Tip type="label" text={tip} render={<span className="flex min-w-0" />}>
                        {shown}
                    </Tip>
                ) : (
                    shown
                )}
            </dd>
        </div>
    );
}

// The label that the card doesn't print, with the value that it may cut.
function tipOf(column: Column, value: unknown) {
    if (typeof value !== 'string' || ('tooltip' in column && column.tooltip) || column.component !== 'TextColumn')
        return;
    const { labels, nameOf } = column as PlainColumn;
    const shown = forValue(labels, value)?.label ?? (nameOf ? undefined : value);
    return shown === undefined ? undefined : `${column.label}: ${shown}`;
}

// A date whose format the host left to the panel.
function isPlainDate(column: Column): column is PlainColumn {
    if (column.component !== 'TextColumn') return false;
    const { format, dateStyle, timeStyle, badge, prefix, suffix, list, separator } = column as PlainColumn;
    return (
        (format === 'date' || format === 'dateTime') &&
        !(dateStyle || timeStyle || badge || prefix || suffix || list || separator)
    );
}

function Day({ column, value, labelled }: { column: PlainColumn; value: string; labelled: boolean }) {
    const locale = useFormattingLocale();
    const panelZone = useTimeZone();
    const zone = { locale, timeZone: column.timezone ?? panelZone };
    const day = formatDay(value, zone);
    if (!day) return cardCell(column, { [column.name]: value }, { truncate: true });
    const more = column.dateTooltip && formatDate(value, { ...zone, format: column.dateTooltip })?.text;
    const full = more && more !== day.full ? `${day.full} · ${more}` : day.full;
    return (
        <Tip
            type="label"
            text={labelled ? full : `${column.label}: ${full}`}
            render={<span className="cursor-default" />}
        >
            <time suppressHydrationWarning dateTime={day.machine}>
                {/* A finger opens no tooltip, so a screen reader reads the whole date. */}
                <span aria-hidden="true">{day.text}</span>
                <span className="sr-only">{day.full}</span>
            </time>
        </Tip>
    );
}
