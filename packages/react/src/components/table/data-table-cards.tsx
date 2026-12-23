import {
    isBuiltinColumn,
    type Alignment,
    type Column,
    type ColumnLayout,
    type ContainerSize,
    type ResourceRecord,
    type ResponsiveCount,
} from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { awaitsLazyState, isEditableColumn } from '@halogenhq/core/table';
import { memo, use, useState, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import {
    DataCell,
    recordLinkColumn,
    RowContext,
    RowsContext,
    sameRow,
    SelectRowCheckbox,
    type RowState,
} from '@/components/table/data-table-cells';
import { imagesOf, openLabel, OPENS_IMAGE } from '@/components/columns/image-column';
import { isBlank } from '@/components/columns/placeholder';
import { useFileViewer } from '@/components/files/use-file-viewer';
import { disclosureToggle } from '@/components/fields/control-state';
import { GridLayout } from '@/components/fields/grid';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { WithSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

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

const ONE_COLUMN: ResponsiveCount = { default: 1 };

type ImageColumn = Extract<Column, { component: 'ImageColumn' }>;

// A value without text has no baseline but its bottom edge, which would lift it over its label, so it centres on it.
const WITHOUT_TEXT = new Set<Column['component']>(['IconColumn', 'ImageColumn', 'ToggleColumn', 'CheckboxColumn']);

// A mouse finds them as it reaches the card, the keyboard as it reaches them, and a selected card keeps its mark. A touch
// screen has no hover, so there they take a row.
const CORNER =
    'pointer-fine:absolute pointer-fine:end-1.5 pointer-fine:top-1.5 pointer-fine:z-1 pointer-fine:rounded-md pointer-fine:border pointer-fine:bg-card pointer-fine:py-0.5 pointer-fine:ps-2 pointer-fine:pe-1.5 pointer-fine:opacity-0 pointer-fine:transition-opacity pointer-fine:duration-(--duration-fast) pointer-fine:group-hover/card:opacity-100 pointer-fine:focus-within:opacity-100 pointer-fine:group-data-[state=selected]/card:opacity-100';

type CardProps = {
    state: RowState;
    columns: Column[];
    // Without one, the columns take their places on the card.
    layout: ColumnLayout[] | undefined;
    // Titles a card whose columns name no title.
    linkColumn: string | undefined;
    // Whether the cards take checkboxes, whose room a card that can't be selected keeps.
    selectable: boolean;
    // `li` by default, as an item of the cards' list.
    as?: 'li' | 'div';
    // Puts the actions under the content, and what it gives with the checkbox over the card's corner, for a card as
    // narrow as a board's column. The same function on each render keeps the card as it is.
    footer?: (state: RowState) => ReactNode;
};

type Props = Omit<CardProps, 'state' | 'as' | 'footer'> & {
    label: string;
    cards: RowState[];
    grid?: ResponsiveCount | null;
    loading: boolean;
};

function cell(column: Column, record: ResourceRecord, truncate?: boolean) {
    return <DataCell column={column} value={record[column.name]} truncate={truncate} card />;
}

export function DataTableCards({ label, cards, grid, loading, ...card }: Props) {
    return (
        <GridLayout
            columns={gridColumns(grid ?? ONE_COLUMN)}
            role="list"
            aria-label={label}
            aria-busy={loading}
            className={cn('gap-2', loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
        >
            {cards.map((state) => (
                <RecordCard key={state.key} state={state} {...card} />
            ))}
        </GridLayout>
    );
}

// The actions float at the end of the first line, a line high and centred on it, so the lines below take the card's
// width. As a table's row does, a card renders again only when what it shows changes, and the selection renders the
// card's box and its checkbox alone.
export const RecordCard = memo(
    function RecordCard({ state, columns, layout, linkColumn, selectable, as: Box = 'li', footer }: CardProps) {
        const rows = use(RowsContext)!;
        const { record } = state;
        const byName = new Map(columns.map((column) => [column.name, column]));
        const image = layout?.length ? undefined : cardImage(columns, linkColumn);
        const click = (event: ReactMouseEvent<HTMLElement>) => rows.click(event, state);
        const checkbox = state.canSelect ? (
            <SelectRowCheckbox />
        ) : (
            selectable && !footer && <span aria-hidden="true" className="size-4 shrink-0" />
        );
        const actions = (
            <>
                {rows.expands && rows.expandToggle(state, true)}
                {rows.actions(state, 'inline')}
            </>
        );
        const content = (
            <>
                <div className="flex min-w-0 items-start gap-2">
                    {/* As a row keeps its checkbox's cell, so that the card's image and lines start where the others' do. */}
                    {!footer && checkbox}
                    {image && <CardImage column={image} value={record[image.name]} />}
                    <div className="min-w-0 flex-1 flow-root">
                        {!footer && (
                            <div className="float-end -my-0.5 ms-2 flex items-center gap-1 empty:hidden pointer-coarse:gap-2.5">
                                {actions}
                            </div>
                        )}
                        {/* Blocks rather than a flex column, which would keep beside the actions all the way down. */}
                        <div className="space-y-1">
                            {layout?.length ? (
                                layout.map((part, index) => (
                                    <Part key={index} part={part} columns={byName} record={record} />
                                ))
                            ) : (
                                <Placed columns={columns} linkColumn={linkColumn} record={record} />
                            )}
                        </div>
                    </div>
                </div>
                {footer && (
                    <div className="flex items-center gap-2 pointer-fine:contents">
                        <div className={cn('flex items-center gap-2 empty:hidden', CORNER)}>
                            {footer(state)}
                            {checkbox}
                        </div>
                        <div className="ms-auto flex items-center gap-1 empty:hidden pointer-coarse:gap-2.5">
                            {actions}
                        </div>
                    </div>
                )}
                {rows.expansion(state)}
            </>
        );
        return (
            <RowContext value={state}>
                <WithSnapshot source={rows.selection} select={({ keys }) => keys.has(state.key)}>
                    {(selected) => (
                        // The click only widens the target of the card's own link and checkbox, which take the keys.
                        // oxlint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-noninteractive-element-interactions
                        <Box
                            data-record-row={state.key}
                            data-state={selected ? 'selected' : undefined}
                            onMouseDown={click}
                            onMouseUp={click}
                            onClick={click}
                            className={cn(
                                '@container group/card relative flex min-w-0 flex-col gap-2 [&_[data-cell-values]]:min-w-0 [&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full rounded-lg border bg-card px-3 py-2.5 text-sm transition-colors duration-(--duration-fast) has-[[data-row-link]]:cursor-pointer has-[[data-loading]]:bg-inset data-[state=selected]:border-primary',
                                rows.tint(record, 0),
                                state.clicks && 'cursor-pointer',
                            )}
                        >
                            {content}
                        </Box>
                    )}
                </WithSnapshot>
            </RowContext>
        );
    },
    (previous, next) =>
        previous.columns === next.columns &&
        previous.layout === next.layout &&
        previous.linkColumn === next.linkColumn &&
        previous.selectable === next.selectable &&
        previous.footer === next.footer &&
        sameRow(previous.state, next.state),
);

// An image that titles its card, as its only column does, holds the card's link and shows there alone.
function cardImage(columns: Column[], linkColumn: string | undefined) {
    const image = columns.find(
        (column): column is ImageColumn => column.card === 'image' && column.component === 'ImageColumn',
    );
    const titles = image?.name === linkColumn && !columns.some((column) => column.card === 'title');
    return titles ? undefined : image;
}

// The card's image keeps its box whether its record has one, it loads or it fails, so that the lines of every card
// start at one place, with no broken image's glyph.
function CardImage({ column, value }: { column: ImageColumn; value: unknown }) {
    const t = useTranslator();
    const [failed, setFailed] = useState<string | null>(null);
    const images = imagesOf(value);
    const file = images[0]?.file;
    const url = images[0]?.url ?? column.defaultUrl ?? null;
    const files = images.flatMap((image) => image.file ?? []);
    const { opener, viewer } = useFileViewer(files);
    const alt = column.decorative ? '' : (column.alt ?? '');
    const height = column.size ?? 40;
    const picture = (text: string) => (
        <img
            src={url ?? undefined}
            alt={text}
            loading="lazy"
            onError={() => setFailed(url)}
            className="size-full object-cover"
        />
    );
    return (
        <span
            data-column={column.name}
            className={cn('flex shrink-0 overflow-hidden bg-muted', column.circular ? 'rounded-full' : 'rounded-md')}
            style={{ width: column.imageWidth ?? height, height }}
        >
            {url && url !== failed && file && (
                <button
                    type="button"
                    aria-label={openLabel(t, alt || file.name, 0, files.length)}
                    className={cn(OPENS_IMAGE, 'size-full focus-visible:ring-inset')}
                    {...opener(0)}
                >
                    {picture('')}
                </button>
            )}
            {url && url !== failed && !file && picture(alt)}
            {viewer}
        </span>
    );
}

// A column without a place stays off the card, but for the one that titles it and the one that holds the link.
function Placed({
    columns,
    linkColumn,
    record,
}: {
    columns: Column[];
    linkColumn: string | undefined;
    record: ResourceRecord;
}) {
    const recordLink = recordLinkColumn(use(RowsContext)!.linkColumns, record);
    const title = columns.find((column) => column.card === 'title') ?? columns.find(({ name }) => name === linkColumn);
    // A card's only column titles it, and takes no second place beside or under itself.
    const badge = columns.find((column) => column !== title && column.card === 'badge' && hasValue(column, record));
    const description = columns.find((column) => column !== title && column.card === 'description');
    const meta = columns.filter(
        (column) =>
            column !== title &&
            (column.name === recordLink
                ? !column.card || column.card === 'meta'
                : column.card === 'meta' && hasValue(column, record)),
    );
    return (
        <>
            {title && (
                // A word longer than the card breaks at its edge: the cell's inline boxes keep to the title's width
                // rather than to their longest word. Beside the actions, a flex row keeps to the room that they leave.
                <div
                    data-column={title.name}
                    className="flex min-w-0 font-medium wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_[data-cell-description]]:line-clamp-1"
                >
                    {cell(title, record)}
                </div>
            )}
            {description && (
                <div data-column={description.name} className="flex min-w-0 text-muted-foreground">
                    <span className="sr-only">{description.label}: </span>
                    {cell(description, record, true)}
                </div>
            )}
            {(badge || meta.length > 0) && (
                // On the values' first lines, which a value of two lines would leave if its label were centred on it.
                // The gap keeps the tooltip of one line 24 px clear of a control on the next, and a link is 24 px high, as
                // the row's controls can be right under it, on a line that stays as high as its text.
                <dl className="flex min-w-0 flex-wrap items-baseline gap-x-3 gap-y-1 text-small [&_a]:-my-1 [&_a]:min-h-6">
                    {/* First, so that the badges of a list's cards line up. */}
                    {badge && (
                        <div className="flex min-w-0">
                            <dt className="sr-only">{badge.label}</dt>
                            <dd data-column={badge.name} className="flex min-w-0">
                                {cell(badge, record)}
                            </dd>
                        </div>
                    )}
                    {meta.map((column) => (
                        <div
                            key={column.name}
                            className={cn(
                                'flex max-w-full min-w-0 gap-1',
                                WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
                            )}
                        >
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

// A card names what its record holds, so a blank value stays off it unless its column stands something in for the blank.
function hasValue(column: Column, record: ResourceRecord) {
    const { placeholder, default: value, defaultUrl } = column as Partial<Record<string, unknown>>;
    return (
        !isBuiltinColumn(column) ||
        isEditableColumn(column) ||
        awaitsLazyState(column, record) ||
        ![record[column.name], placeholder, value, defaultUrl].every(isBlank)
    );
}

type PartProps = {
    part: ColumnLayout;
    columns: Map<string, Column>;
    record: ResourceRecord;
};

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
            <CollapsibleTrigger
                render={<Button type="button" variant="ghost" size="sm" className={cn('-ms-2', disclosureToggle)} />}
            >
                {t(open ? 'table.panel.hide' : 'table.panel.show')}
            </CollapsibleTrigger>
            <CollapsibleContent className={cn(surface, 'w-full')}>{children}</CollapsibleContent>
        </Collapsible>
    );
}
