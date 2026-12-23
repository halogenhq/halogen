import {
    foldSearch,
    isBlankText,
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    orderedColumns,
    sameLayout,
    withMoved,
    withOrder,
    withPinned,
    withVisibility,
    withWidth,
    type Column,
    type TableLayout,
} from '@halogenhq/core';
import { ArrowDownIcon, ArrowUpIcon, EllipsisVerticalIcon, PinIcon, SearchIcon } from 'lucide-react';
import { useId, useState, type ComponentProps, type ReactNode } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// How much an arrow key in a column's width field changes it, in pixels.
const WIDTH_STEP = 16;

// As many columns as a list shows without a search.
const SEARCHED_FROM = 10;

type Props = {
    columns: Column[];
    layout: TableLayout;
    // What Reset returns to.
    defaultLayout: TableLayout;
    // Pinning a column keeps the width it renders at.
    measure: (id: string) => number | undefined;
    // The table keeps the column that names each row after the pinned ones while the viewer doesn't pin it.
    title?: string;
    onChange: (layout: TableLayout) => void;
};

// The columns in the table's order, which each change lays out at once.
export function ColumnManager({ columns, layout, defaultLayout, measure, title, onChange }: Props) {
    const t = useTranslator();
    const id = useId();
    const [search, setSearch] = useState('');
    const byName = new Map(columns.map((column) => [column.name, column]));
    const names = columns.map((column) => column.name);
    const kept = title !== undefined && names.includes(title) && !layout.pinned.includes(title) ? title : undefined;
    const ordered = withKept(orderedColumns(layout, names), layout.pinned, kept);
    const movable = names.filter((name) => name !== kept);
    const wanted = foldSearch(search.trim());
    const found = ordered.filter((name) => foldSearch(byName.get(name)!.label).includes(wanted));
    // A drag among the columns that a search found says nothing of the others.
    const sorts = wanted === '' && movable.length > 1;
    return (
        <section aria-labelledby={`${id}-heading`} className="flex flex-col gap-2">
            <div className="flex min-h-control-sm items-center justify-between gap-2">
                <h3 id={`${id}-heading`} className="text-sm font-medium">
                    {t('table.columns')}
                </h3>
                {!sameLayout(layout, defaultLayout, columns) && (
                    <Button variant="ghost" size="sm" className="-me-2" onClick={() => onChange(defaultLayout)}>
                        {t('table.layout.reset')}
                    </Button>
                )}
            </div>
            {columns.length >= SEARCHED_FROM && (
                <div className="relative">
                    <SearchIcon
                        aria-hidden="true"
                        className="pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                    />
                    <Input
                        value={search}
                        onValueChange={setSearch}
                        aria-label={t('table.layout.search')}
                        placeholder={t('table.layout.search')}
                        className={cn('h-control ps-8', fieldSurface)}
                    />
                </div>
            )}
            <SortableInstructions id={`${id}-instructions`} />
            {found.length === 0 && (
                <p role="status" className="py-2 text-sm text-muted-foreground">
                    {t('table.layout.no_columns')}
                </p>
            )}
            <SortableList
                keys={found.filter((name) => name !== kept)}
                onReorder={(order) => onChange(withOrder(layout, order))}
                render={<ul aria-labelledby={`${id}-heading`} />}
                className="-mx-1 flex flex-col"
            >
                {(order) =>
                    withKept(order, layout.pinned, found.includes(kept ?? '') ? kept : undefined).map((name) => {
                        const { label, toggleable } = byName.get(name)!;
                        const isKept = name === kept;
                        const isPinned = isKept || layout.pinned.includes(name);
                        const checkbox = `${id}-${name}`;
                        const row = (
                            <>
                                {sorts &&
                                    (isKept ? (
                                        <span className="size-6 shrink-0" />
                                    ) : (
                                        <SortableHandle
                                            value={name}
                                            label={label}
                                            instructions={`${id}-instructions`}
                                            size="xs"
                                            className="relative hit-area text-muted-foreground"
                                        />
                                    ))}
                                <Checkbox
                                    id={checkbox}
                                    checked={layout.columnVisibility[name] !== false}
                                    disabled={!toggleable}
                                    onCheckedChange={(checked) =>
                                        onChange(withVisibility(layout, name, checked === true))
                                    }
                                />
                                <Label
                                    htmlFor={checkbox}
                                    className="min-w-0 flex-1 self-stretch py-1.5 leading-5 font-normal"
                                >
                                    <span className="truncate">{label}</span>
                                </Label>
                                <IconButton
                                    label={t('table.layout.pin', { label })}
                                    aria-pressed={isPinned}
                                    disabled={isKept}
                                    onClick={() => onChange(withPinned(layout, name, !isPinned, measure(name)))}
                                >
                                    <PinIcon className={isPinned ? 'text-primary-text' : 'text-muted-foreground'} />
                                </IconButton>
                                <ColumnOptions
                                    label={label}
                                    width={layout.columnSizing[name]}
                                    onWidth={(width) => onChange(withWidth(layout, name, width))}
                                    // A pinned column moves among the pinned ones, and any other among the rest.
                                    group={ordered.filter(
                                        (other) =>
                                            other !== kept &&
                                            layout.pinned.includes(other) === layout.pinned.includes(name),
                                    )}
                                    name={name}
                                    onMove={(offset) => onChange(withMoved(layout, movable, name, offset))}
                                />
                            </>
                        );
                        const place = 'flex min-h-8 items-center gap-2 rounded-md px-1 has-[label:hover]:bg-inset';
                        return isKept ? (
                            <li key={name} data-column={name} className={place}>
                                {row}
                            </li>
                        ) : (
                            <SortableItem
                                key={name}
                                value={name}
                                data-column={name}
                                render={<li />}
                                className={cn(place, 'data-dragging:bg-popover')}
                            >
                                {row}
                            </SortableItem>
                        );
                    })
                }
            </SortableList>
        </section>
    );
}

function withKept(ordered: string[], pinned: string[], kept: string | undefined) {
    if (kept === undefined) return ordered;
    const rest = ordered.filter((name) => name !== kept);
    const at = rest.filter((name) => pinned.includes(name)).length;
    return [...rest.slice(0, at), kept, ...rest.slice(at)];
}

type OptionsProps = {
    label: string;
    name: string;
    group: string[];
    width: number | undefined;
    onWidth: (width: number | undefined) => void;
    onMove: (offset: -1 | 1) => void;
};

// The width is a field, which a menu can't hold.
function ColumnOptions({ label, name, group, width, onWidth, onMove }: OptionsProps) {
    const t = useTranslator();
    const place = group.indexOf(name);
    const moves = [
        { offset: -1, text: t('table.layout.move_up', { label }), icon: ArrowUpIcon, disabled: place <= 0 },
        {
            offset: 1,
            text: t('table.layout.move_down', { label }),
            icon: ArrowDownIcon,
            disabled: place < 0 || place === group.length - 1,
        },
    ] as const;
    return (
        <Popover>
            <Tooltip type="label">
                <TooltipTrigger
                    render={
                        <PopoverTrigger
                            render={
                                <Button
                                    variant="ghost"
                                    iconOnly
                                    size="xs"
                                    className="relative hit-area text-muted-foreground"
                                />
                            }
                        />
                    }
                >
                    <EllipsisVerticalIcon aria-hidden="true" />
                </TooltipTrigger>
                <TooltipContent>{t('table.layout.options', { label })}</TooltipContent>
            </Tooltip>
            <PopoverContent align="end" aria-label={label} className="w-60 gap-3 p-3">
                <WidthField width={width} label={t('table.layout.width', { label })} onChange={onWidth} />
                <div className="flex flex-col gap-2">
                    {moves.map(({ offset, text, icon: MoveIcon, disabled }) => (
                        <Button
                            key={offset}
                            variant="outline"
                            size="sm"
                            className="justify-start"
                            focusableWhenDisabled
                            disabled={disabled}
                            onClick={() => onMove(offset)}
                        >
                            <MoveIcon aria-hidden="true" />
                            <span className="truncate">{text}</span>
                        </Button>
                    ))}
                </div>
            </PopoverContent>
        </Popover>
    );
}

// Disabled ones keep the focus, so that their tooltip shows.
function IconButton({
    label,
    children,
    ...props
}: ComponentProps<typeof Button> & { label: string; children: ReactNode }) {
    return (
        <Tooltip type="label">
            <TooltipTrigger
                render={
                    <Button
                        variant="ghost"
                        iconOnly
                        size="xs"
                        className="relative hit-area"
                        aria-label={label}
                        focusableWhenDisabled
                        {...props}
                    />
                }
            >
                {children}
            </TooltipTrigger>
            <TooltipContent>{label}</TooltipContent>
        </Tooltip>
    );
}

type WidthFieldProps = {
    width: number | undefined;
    label: string;
    onChange: (width: number | undefined) => void;
};

// An empty field gives the column its own width again.
function WidthField({ width, label, onChange }: WidthFieldProps) {
    const t = useTranslator();
    const id = useId();
    const [typed, setTyped] = useState<string | null>(null);
    const commit = () => {
        if (typed === null) return;
        const value = Number(typed);
        onChange(isBlankText(typed) || !Number.isFinite(value) ? undefined : value);
        setTyped(null);
    };
    return (
        <div className="flex flex-col gap-1.5">
            <Label htmlFor={id}>{label}</Label>
            <Input
                id={id}
                type="number"
                inputMode="numeric"
                min={MIN_COLUMN_WIDTH}
                max={MAX_COLUMN_WIDTH}
                step={WIDTH_STEP}
                placeholder={t('table.layout.auto')}
                value={typed ?? (width === undefined ? '' : String(width))}
                onValueChange={setTyped}
                onBlur={commit}
                onKeyDown={(event) => event.key === 'Enter' && commit()}
                className={cn('h-control', fieldSurface)}
            />
        </div>
    );
}
