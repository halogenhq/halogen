import {
    isBlankText,
    errorId,
    initialValues,
    shownFields,
    type Alignment,
    type Component,
    type FieldProps,
    type FormStore,
    type Repeater,
    type RepeaterColumn,
} from '@halogenhq/core';
import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
import type { FormDataConvertible } from '@inertiajs/core';
import { ChevronDownIcon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { disclosureToggle } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText, RequiredMark } from '@/components/fields/field-label';
import {
    AddBetween,
    AddButton,
    ItemActions,
    ItemList,
    itemStore,
    type ListAbilities,
    listAbilities,
    listEdits,
    ListItem,
    remove,
    useItemKeys,
} from '@/components/fields/item-list';
import { SortableInstructions } from '@/components/fields/sortable';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { FieldError, FieldSet } from '@/components/ui/field';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type Item = Record<string, FormDataConvertible>;

type Props = FieldProps<Repeater> & {
    /** The form's store, which each item's store narrows to the item. */
    store: FormStore;
    /**
     * Renders an item's `components`, all of the repeater's children unless a table's cell names one, over its store,
     * their controls' ids starting with `idPrefix`, beside `siblings`, the other items.
     */
    renderItem: (store: FormStore, idPrefix: string, siblings: Item[], components?: Component[]) => ReactNode;
};

/**
 * The repeater's items, each laying out its components over the item's values: a card per item, one under another or
 * in the repeater's `grid`, a row per item of its `table`, or with `simple`, the item's one field alone. The user
 * drags an item by its handle, or moves it from the keyboard, as screen readers hear (`SortableList`), and with
 * `reorderableWithButtons`, by buttons that move it up and down. An item's buttons clone and delete it, the deletion
 * after a confirmation with `requiresDeleteConfirmation`, collapse it, and run the repeater's `extraItemActions` on its
 * values. A button under the list, at `addActionAlignment`, adds an item of the components' defaults, and with
 * `addBetween`, a button between two items adds one there. An item's heading is its `itemLabel` value or its
 * position, after its number with `itemNumbers`, on one line unless `withoutItemLabelTruncation` is set. An item's fields
 * evaluate their conditions over the item, and show the server's errors under their path, such as `members.1.name`.
 * A collapsed item keeps its fields mounted, and expands when one of them has an error or fails the browser's
 * validation.
 */
export function RepeaterField(props: Props) {
    const { component, value, onChange, id, error, disabled, store, renderItem } = props;
    const { label, maxItems, itemLabel, addActionLabel } = component;
    const t = useTranslator();
    const instructions = useId();
    const items = Array.isArray(value) ? (value as Item[]) : [];
    const [keys, setKeys, initial] = useItemKeys(items.length);
    const full = maxItems != null && items.length >= maxItems;
    const can = listAbilities(component, disabled, full);
    const edit = listEdits(items, keys, (next, nextKeys) => {
        store.moveItems(
            component.name,
            nextKeys.map((key) => keys.indexOf(key)),
        );
        setKeys(nextKeys);
        onChange(next);
    });
    const blank = () => initialValues(shownFields(component.children, store.operation)) as Item;
    // An item without its label yet is "Item 3", which already holds its number, so only a label takes one.
    const headingOf = (index: number) => {
        const label = itemLabelOf(items[index], itemLabel);
        if (label === undefined) return t('forms.fields.repeater.item', { position: index + 1 });
        return component.itemNumbers ? t('forms.fields.repeater.numbered', { position: index + 1, label }) : label;
    };

    const item = (index: number) => {
        const path = `${component.name}.${index}`;
        const itemStoreOf = (components: Component[]) =>
            itemStore(store, components, path, items[index], disabled, t, (next) =>
                onChange(items.map((other, at) => (at === index ? next : other))),
            );
        return {
            path,
            heading: headingOf(index),
            store: itemStoreOf(component.children),
            invalid: Object.keys(store.errors).some((key) => key === path || key.startsWith(`${path}.`)),
            siblings: remove(items, index),
        };
    };

    const actions = (index: number, heading: string, itemStore: FormStore) => (
        <ItemActions
            index={index}
            count={items.length}
            heading={heading}
            can={can}
            edit={edit}
            clone={() => edit.insert(index + 1, structuredClone(items[index]))}
            confirm={!!component.requiresDeleteConfirmation}
            extra={component.extraItemActions}
            store={itemStore}
        />
    );

    const addButton = can.add && (
        <AddButton
            id={items.length === 0 ? id : undefined}
            alignment={component.addActionAlignment}
            onClick={() => edit.insert(items.length, blank())}
        >
            {addActionLabel ?? t('forms.fields.repeater.add', { label })}
        </AddButton>
    );

    let body: ReactNode;
    if (component.table?.length) {
        body = (
            <RepeaterTable
                component={component}
                keys={keys}
                instructions={instructions}
                can={can}
                onReorder={edit.reorder}
                labelOf={headingOf}
                row={(index, handle) => {
                    const { heading, store: itemStore, siblings } = item(index);
                    // The handle and the actions sit in a box of the inputs' height, at their top, on their middle.
                    const y = component.compact ? 'py-1' : 'py-2';
                    return (
                        <>
                            {handle && (
                                <TableCell className={cn('w-0 pe-0 align-top', y)}>
                                    <div className={CONTROL_ROW}>{handle}</div>
                                </TableCell>
                            )}
                            {component.children.map((child, column) => (
                                <TableCell
                                    key={column}
                                    className={cn('align-top', component.compact ? 'p-1' : 'px-2 py-2')}
                                >
                                    {renderItem(itemStore, `${id}.${index}.`, siblings, [inCell(child)])}
                                </TableCell>
                            ))}
                            <TableCell className={cn('w-0 ps-0 align-top', y)}>
                                <div className={cn(CONTROL_ROW, 'justify-end gap-1')}>
                                    {actions(index, heading, itemStore)}
                                </div>
                                {store.errors[`${component.name}.${index}`] && (
                                    <FieldError id={errorId(`${id}.${index}`)}>
                                        {store.errors[`${component.name}.${index}`]}
                                    </FieldError>
                                )}
                            </TableCell>
                        </>
                    );
                }}
            />
        );
    } else {
        const grid = component.grid && !component.simple ? gridColumns(component.grid) : undefined;
        const layout = grid
            ? choiceLayout(grid)
            : { className: cn('grid grid-cols-1', component.compact ? 'gap-2' : 'gap-3') };
        body = (
            <ItemList
                keys={keys}
                instructions={instructions}
                reorderable={can.reorder}
                onReorder={edit.reorder}
                labelOf={headingOf}
                orientation={grid ? 'grid' : 'vertical'}
                className={layout.className}
                style={'style' in layout ? (layout.style as CSSProperties) : undefined}
            >
                {(index, key, handle, sortable) => {
                    const { heading, store: itemStore, invalid, siblings, path } = item(index);
                    const between = can.add && component.addBetween && !grid && index < items.length - 1 && (
                        <AddBetween
                            label={t('forms.fields.repeater.add_between', { label: heading })}
                            onClick={() => edit.insert(index + 1, blank())}
                        />
                    );
                    const content = renderItem(itemStore, `${id}.${index}.`, siblings);
                    return (
                        <ListItem key={key} value={key} sortable={sortable}>
                            {component.simple ? (
                                <SimpleItem
                                    heading={heading}
                                    handle={handle}
                                    actions={actions(index, heading, itemStore)}
                                    error={store.errors[path]}
                                    errorId={errorId(`${id}.${index}`)}
                                >
                                    {content}
                                </SimpleItem>
                            ) : (
                                <RepeaterItem
                                    heading={heading}
                                    handle={handle}
                                    collapsible={!!component.collapsible}
                                    collapsed={!!component.collapsed && initial.has(key)}
                                    compact={!!component.compact}
                                    truncate={!component.withoutItemLabelTruncation}
                                    invalid={invalid}
                                    error={store.errors[path]}
                                    errorId={errorId(`${id}.${index}`)}
                                    actions={actions(index, heading, itemStore)}
                                >
                                    {content}
                                </RepeaterItem>
                            )}
                            {between}
                        </ListItem>
                    );
                }}
            </ItemList>
        );
    }

    return (
        // A fieldset is at least as wide as its content, and an item's header doesn't wrap: on a phone the items would
        // widen the field past its column rather than cut their headings short.
        <FieldSet data-invalid={!!error} className="min-w-0">
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid grid-cols-1 gap-3">
                {items.length > 0 && body}
                {addButton}
            </div>
            {can.reorder && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

/** The rows of a table repeater, under its columns' headers, each with its handle, cells and buttons. */
function RepeaterTable({
    component,
    keys,
    instructions,
    can,
    onReorder,
    labelOf,
    row,
}: {
    component: Repeater;
    keys: string[];
    instructions: string;
    can: ListAbilities;
    onReorder: (order: string[]) => void;
    labelOf: (index: number) => string;
    row: (index: number, handle: ReactNode) => ReactNode;
}) {
    const t = useTranslator();
    return (
        <div className="overflow-hidden rounded-lg border">
            <Table className={cn('fields-fill', component.compact && 'text-sm')}>
                <TableHeader>
                    <TableRow>
                        {can.reorder && (
                            <TableHead className="w-0 pe-0">
                                <span className="sr-only">{t('forms.fields.sortable.column')}</span>
                            </TableHead>
                        )}
                        {component.table?.map((column, index) => (
                            <ColumnHead key={index} column={column} />
                        ))}
                        <TableHead className="w-0">
                            <span className="sr-only">{t('table.actions.label')}</span>
                        </TableHead>
                    </TableRow>
                </TableHeader>
                <ItemList
                    keys={keys}
                    instructions={instructions}
                    reorderable={can.reorder}
                    onReorder={onReorder}
                    labelOf={labelOf}
                    render={<TableBody />}
                >
                    {(index, key, handle, sortable) => (
                        <ListItem key={key} value={key} sortable={sortable} render={<TableRow />}>
                            {row(index, handle)}
                        </ListItem>
                    )}
                </ItemList>
            </Table>
        </div>
    );
}

const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };

const CONTROL_ROW = 'flex h-control items-center';

/**
 * A column's header, at the column's width. The width is its minimum too, and a column without one keeps the
 * column minimum, so that a narrow form scrolls the table sideways rather than squeeze a column's control below what
 * it shows.
 */
function ColumnHead({ column }: { column: RepeaterColumn }) {
    return (
        <TableHead
            className={cn(
                column.alignment && ALIGNMENTS[column.alignment],
                column.wrapHeader && 'whitespace-normal',
                !column.width && 'min-w-column',
            )}
            style={column.width ? { width: column.width, minWidth: column.width } : undefined}
        >
            <span className={cn(column.hiddenHeaderLabel && 'sr-only')}>{column.label}</span>
            {column.required && <RequiredMark />}
        </TableHead>
    );
}

/** A table's cell holds its component without its label, which the column's header shows and screen readers hear. */
function inCell(component: Component): Component {
    return { ...component, hiddenLabel: true } as Component;
}

type ItemProps = {
    heading: string;
    /** What the heading starts with, such as a block's icon. */
    icon?: ReactNode;
    /** The handle that drags the item, in a list that reorders. */
    handle?: ReactNode;
    collapsible: boolean;
    /** Whether the item starts collapsed. */
    collapsed: boolean;
    /** Whether the card takes less room. */
    compact?: boolean;
    /** Whether a long heading is cut to one line. */
    truncate?: boolean;
    /** Whether one of the item's fields has an error, which expands it. */
    invalid: boolean;
    /** The error of the item itself, such as one that isn't an object. */
    error?: string;
    errorId: string;
    actions: ReactNode;
    children: ReactNode;
};

export function RepeaterItem({
    heading,
    icon,
    handle,
    collapsible,
    collapsed,
    compact,
    truncate = true,
    invalid,
    error,
    errorId,
    actions,
    children,
}: ItemProps) {
    const [open, setOpen] = useState(!collapsed || invalid);
    const [wasInvalid, setWasInvalid] = useState(invalid);
    const root = useRef<HTMLDivElement>(null);
    const headingId = useId();

    if (invalid !== wasInvalid) {
        setWasInvalid(invalid);
        if (invalid) setOpen(true);
    }

    useEffect(() => {
        const element = root.current;
        if (!element || !collapsible) return;
        // `invalid` doesn't bubble, so it is caught on the way down. Expanding at once lets the browser focus the
        // control it reports.
        const expand = () => flushSync(() => setOpen(true));
        element.addEventListener('invalid', expand, true);
        return () => element.removeEventListener('invalid', expand, true);
    }, [collapsible]);

    const expanded = open || !collapsible;
    return (
        <Collapsible
            ref={root}
            open={expanded}
            onOpenChange={setOpen}
            role="group"
            aria-labelledby={headingId}
            data-invalid={invalid || undefined}
            className="rounded-lg border bg-card text-card-foreground data-invalid:border-destructive"
        >
            <div
                className={cn('flex items-center gap-1 pe-1.5', compact ? 'py-1 ps-1.5' : 'py-1.5', !handle && 'ps-3')}
            >
                {handle}
                {icon}
                <span
                    id={headingId}
                    className={cn('min-w-0 flex-1 text-sm font-medium', truncate ? 'truncate' : 'break-words')}
                >
                    {heading}
                </span>
                {actions}
                {collapsible && (
                    <CollapsibleTrigger
                        render={
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                className={disclosureToggle}
                                aria-label={heading}
                            />
                        }
                    >
                        <ChevronDownIcon
                            aria-hidden="true"
                            className={cn('transition-transform', expanded && 'rotate-180')}
                        />
                    </CollapsibleTrigger>
                )}
            </div>
            <CollapsibleContent keepMounted>
                <div className={cn('grid grid-cols-1 border-t', compact ? 'gap-1.5 p-2' : 'gap-2 p-3')}>
                    {children}
                    {error && <FieldError id={errorId}>{error}</FieldError>}
                </div>
            </CollapsibleContent>
        </Collapsible>
    );
}

/** An item of a simple repeater: its handle, its one field and its buttons on a line, named by its heading. */
function SimpleItem({
    heading,
    handle,
    actions,
    error,
    errorId,
    children,
}: {
    heading: string;
    handle: ReactNode;
    actions: ReactNode;
    error?: string;
    errorId: string;
    children: ReactNode;
}) {
    return (
        <div role="group" aria-label={heading} className="grid gap-1">
            <div className="flex items-start gap-1">
                {handle}
                <div className="min-w-0 flex-1">{children}</div>
                {actions}
            </div>
            {error && <FieldError id={errorId}>{error}</FieldError>}
        </div>
    );
}

/** The item's `itemLabel` value, unless it has none yet. */
function itemLabelOf(item: Item, itemLabel: string | null | undefined) {
    const value = itemLabel ? item[itemLabel] : undefined;
    return (typeof value === 'string' && !isBlankText(value)) || typeof value === 'number' ? String(value) : undefined;
}
