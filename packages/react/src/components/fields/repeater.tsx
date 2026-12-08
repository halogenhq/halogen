import {
    derivedValues,
    errorId,
    followers,
    initialValues,
    resolveForm,
    runTransform,
    shownFields,
    type Alignment,
    type AnyComponent,
    type FieldProps,
    type FormAction,
    type FormStore,
    type Repeater,
    type RepeaterColumn,
    type Translator,
} from '@halogenhq/core';
import { inOrder } from '@halogenhq/core/sortable';
import type { FormDataConvertible } from '@inertiajs/core';
import { renderElement, type PartProps } from '@ui-sdk/react/primitive';
import { cn } from 'cn';
import { ArrowDownIcon, ArrowUpIcon, ChevronDownIcon, CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { FieldHeading, FieldHelperText, RequiredMark } from '@/components/fields/field-label';
import { FormActionTrigger } from '@/components/fields/form-action-trigger';
import { choiceLayout, gridColumns } from '@/components/fields/grid';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { FieldError, FieldSet } from '@/components/ui/field';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import { copied } from '@/lib/form-store';

export type Item = Record<string, FormDataConvertible>;

type Props = FieldProps<Repeater> & {
    /** The form's store, which each item's store narrows to the item. */
    store: FormStore;
    /**
     * Renders an item's `components`, all of the repeater's children unless a table's cell names one, over its store,
     * their controls' ids starting with `idPrefix`, beside `siblings`, the other items.
     */
    renderItem: (store: FormStore, idPrefix: string, siblings: Item[], components?: AnyComponent[]) => ReactNode;
};

/**
 * The repeater's items, each laying out its components over the item's values: a card per item, one under another or
 * in the repeater's `grid`, a row per item of its `table`, or with `simple`, the item's one field alone. The user
 * drags an item by its handle, or moves it from the keyboard, as screen readers hear (`SortableList`), and with
 * `reorderableWithButtons`, by buttons that move it up and down. An item's buttons clone and delete it, the deletion
 * after a confirmation with `requiresDeleteConfirmation`, collapse it, and run the repeater's `extraItemActions` on its
 * values. A button under the list, at `addActionAlignment`, adds an item of the components' defaults, and with
 * `addBetween`, a button between two items adds one there. An item's heading is its `itemLabel` value or its
 * position, after its number with `itemNumbers`, on one line unless `truncateItemLabel` is off. An item's fields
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
        setKeys(nextKeys);
        onChange(next);
    });
    const blank = () => initialValues(shownFields(component.children, store.operation)) as Item;
    const headingOf = (index: number) => {
        const heading = itemHeading(t, items[index], itemLabel, index);
        return component.itemNumbers && itemLabel
            ? t('forms.fields.repeater.numbered', { position: index + 1, label: heading })
            : heading;
    };

    const item = (index: number) => {
        const path = `${component.name}.${index}`;
        const itemStoreOf = (components: AnyComponent[]) =>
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
                    return (
                        <>
                            {handle && <TableCell className="w-0 pe-0">{handle}</TableCell>}
                            {component.children.map((child, column) => (
                                <TableCell
                                    key={column}
                                    className={cn('align-top', component.compact ? 'p-1' : 'px-2 py-2')}
                                >
                                    {renderItem(itemStore, `${id}.${index}.`, siblings, [inCell(child)])}
                                </TableCell>
                            ))}
                            <TableCell className="w-0 ps-0 align-top">
                                <div className="flex items-center justify-end gap-1 py-1">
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
        const layout = grid ? choiceLayout(grid) : { className: cn('grid', component.compact ? 'gap-2' : 'gap-3') };
        body = (
            <ItemList
                keys={keys}
                instructions={instructions}
                reorderable={can.reorder}
                onReorder={edit.reorder}
                labelOf={headingOf}
                orientation={grid ? 'grid' : 'vertical'}
                className={layout.className}
                style={'style' in layout ? layout.style : undefined}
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
                                    truncate={component.truncateItemLabel !== false}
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
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid gap-3">
                {items.length > 0 && body}
                {addButton}
            </div>
            {can.reorder && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

/** What the user may do with a list's items, by the list's options, its lock and whether it is full. */
export type ListAbilities = {
    add: boolean;
    delete: boolean;
    reorder: boolean;
    buttons: boolean;
    clone: boolean;
};

export function listAbilities(
    component: {
        addable?: boolean;
        deletable?: boolean;
        reorderable?: boolean;
        reorderableWithButtons?: boolean;
        cloneable?: boolean;
    },
    disabled: boolean,
    full: boolean,
): ListAbilities {
    const reorder = !disabled && component.reorderable !== false;
    return {
        add: !disabled && component.addable !== false && !full,
        delete: !disabled && component.deletable !== false,
        reorder,
        buttons: reorder && !!component.reorderableWithButtons,
        clone: !disabled && !!component.cloneable && !full,
    };
}

/** The changes a list's items take, each written with the items' keys, which follow them. */
export type ListEdits<T> = {
    move: (index: number, to: number) => void;
    /** Puts `item` at `index`, and gives back its key. */
    insert: (index: number, item: T) => string;
    remove: (index: number) => void;
    /** Puts the items in `order`, a move's order of their keys. */
    reorder: (order: string[]) => void;
};

export function listEdits<T>(items: T[], keys: string[], write: (items: T[], keys: string[]) => void): ListEdits<T> {
    return {
        move: (index, to) => write(swap(items, index, to), swap(keys, index, to)),
        insert: (index, item) => {
            const key = newKey();
            write(insert(items, index, item), insert(keys, index, key));
            return key;
        },
        remove: (index) => write(remove(items, index), remove(keys, index)),
        reorder: (order) => write(inOrder(items, keys, order), order),
    };
}

type ItemListProps = {
    keys: string[];
    /** The id of the `SortableInstructions` that the list's handles point to. */
    instructions: string;
    reorderable: boolean;
    onReorder: (order: string[]) => void;
    /** What screen readers call the item at an index. */
    labelOf: (index: number) => string;
    orientation?: 'vertical' | 'grid';
    className?: string;
    style?: CSSProperties;
    /** Renders the list as another element, such as a table's body. */
    render?: ReactElement;
    /** Draws the item at `index`, whose key is `key`, with its handle when the list is `sortable`. */
    children: (index: number, key: string, handle: ReactNode, sortable: boolean) => ReactNode;
};

/**
 * A list's items in their order: a `SortableList` whose items the user moves by their handles, in the order a move
 * shows, or the items alone when the list doesn't reorder.
 */
export function ItemList({
    keys,
    instructions,
    reorderable,
    onReorder,
    labelOf,
    orientation,
    children,
    ...props
}: ItemListProps) {
    if (!reorderable) {
        const items = keys.map((key, index) => children(index, key, null, false));
        return renderElement('div', { className: props.className, style: props.style, children: items }, props.render);
    }
    return (
        <SortableList
            keys={keys}
            onReorder={onReorder}
            labelOf={(key) => labelOf(keys.indexOf(key))}
            orientation={orientation}
            className={props.className}
            style={props.style}
            render={props.render}
        >
            {(order) =>
                order.map((key) => {
                    const index = keys.indexOf(key);
                    if (index < 0) return null;
                    const handle = <SortableHandle value={key} label={labelOf(index)} instructions={instructions} />;
                    return children(index, key, handle, true);
                })
            }
        </SortableList>
    );
}

/** An item of an `ItemList`: a `SortableItem` in a list that reorders, or a plain element. */
export function ListItem({ value, sortable, ...props }: { value: string; sortable: boolean } & PartProps<'div'>) {
    if (sortable) return <SortableItem value={value} {...props} />;
    const { render, className, children, ...rest } = props;
    return renderElement(
        'div',
        {
            ...rest,
            className: typeof className === 'string' ? className : undefined,
            children: typeof children === 'function' ? null : children,
        },
        render,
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
            <Table className={cn(component.compact && 'text-sm')}>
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

/**
 * A column's header, at the column's width. The width is its minimum too, so that a narrow form scrolls the table
 * sideways rather than squeeze a column's control below what it shows.
 */
function ColumnHead({ column }: { column: RepeaterColumn }) {
    return (
        <TableHead
            className={cn(column.alignment && ALIGNMENTS[column.alignment], column.wrapHeader && 'whitespace-normal')}
            style={column.width ? { width: column.width, minWidth: column.width } : undefined}
        >
            <span className={cn(column.hiddenHeaderLabel && 'sr-only')}>{column.label}</span>
            {column.required && <RequiredMark />}
        </TableHead>
    );
}

/** A table's cell holds its component without its label, which the column's header shows and screen readers hear. */
function inCell(component: AnyComponent): AnyComponent {
    return { ...component, hiddenLabel: true } as AnyComponent;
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
                        render={<Button type="button" variant="ghost" size="icon-sm" aria-label={heading} />}
                    >
                        <ChevronDownIcon
                            aria-hidden="true"
                            className={cn('transition-transform', expanded && 'rotate-180')}
                        />
                    </CollapsibleTrigger>
                )}
            </div>
            <CollapsibleContent keepMounted>
                <div className={cn('grid border-t', compact ? 'gap-1.5 p-2' : 'gap-2 p-3')}>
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

/**
 * An item's own buttons: up and down with `buttons`, clone, delete, after a confirmation when `confirm` asks for one,
 * and the list's `extra` actions, which run on the item's `store`.
 */
export function ItemActions({
    index,
    count,
    heading,
    can,
    edit,
    clone,
    confirm,
    extra,
    store,
    before,
}: {
    index: number;
    count: number;
    heading: string;
    can: ListAbilities;
    edit: Pick<ListEdits<never>, 'move' | 'remove'>;
    /** Adds the item's copy after it, or nothing when the list takes none. */
    clone?: () => void;
    confirm: boolean;
    extra?: FormAction[] | null;
    store?: FormStore;
    /** Buttons that come first, such as a block's Edit. */
    before?: ReactNode;
}) {
    const t = useTranslator();
    return (
        <>
            {before}
            {store &&
                extra?.map((action) => {
                    const state = store.actionState(action);
                    return (
                        state && (
                            <FormActionTrigger
                                key={action.name}
                                action={action}
                                state={state}
                                store={store}
                                place="affix"
                            />
                        )
                    );
                })}
            {can.buttons && (
                <>
                    <ItemButton
                        label={t('forms.fields.repeater.move_up', { label: heading })}
                        disabled={index === 0}
                        onClick={() => edit.move(index, index - 1)}
                    >
                        <ArrowUpIcon />
                    </ItemButton>
                    <ItemButton
                        label={t('forms.fields.repeater.move_down', { label: heading })}
                        disabled={index === count - 1}
                        onClick={() => edit.move(index, index + 1)}
                    >
                        <ArrowDownIcon />
                    </ItemButton>
                </>
            )}
            {can.clone && clone && (
                <ItemButton label={t('forms.fields.repeater.clone', { label: heading })} onClick={clone}>
                    <CopyIcon />
                </ItemButton>
            )}
            {can.delete && <DeleteButton heading={heading} confirm={confirm} onDelete={() => edit.remove(index)} />}
        </>
    );
}

/** The button that deletes an item, at once or once the user confirms. */
function DeleteButton({ heading, confirm, onDelete }: { heading: string; confirm: boolean; onDelete: () => void }) {
    const t = useTranslator();
    const label = t('forms.fields.repeater.delete', { label: heading });
    const [open, setOpen] = useState(false);
    if (!confirm) {
        return (
            <ItemButton label={label} onClick={onDelete}>
                <Trash2Icon />
            </ItemButton>
        );
    }
    return (
        <>
            <ItemButton label={label} onClick={() => setOpen(true)}>
                <Trash2Icon />
            </ItemButton>
            <AlertDialog open={open} onOpenChange={setOpen}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {t('forms.fields.repeater.confirm_delete', { label: heading })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {t('forms.fields.repeater.confirm_delete_description')}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            onClick={() => {
                                setOpen(false);
                                onDelete();
                            }}
                        >
                            {label}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </>
    );
}

const ADD_ALIGNMENTS: Record<Alignment, string> = {
    start: 'justify-self-start',
    center: 'justify-self-center',
    end: 'justify-self-end',
};

/** Where a list's add button sits under it: at its `alignment`, or at its start. */
export function addAlignment(alignment?: Alignment | null) {
    return ADD_ALIGNMENTS[alignment ?? 'start'];
}

/** The button under a list that adds an item, at the list's `alignment`. */
export function AddButton({
    id,
    alignment,
    onClick,
    children,
}: {
    id?: string;
    alignment?: Alignment | null;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <Button
            type="button"
            variant="outline"
            size="sm"
            className={cn('w-fit', addAlignment(alignment))}
            id={id}
            onClick={onClick}
        >
            <PlusIcon aria-hidden="true" data-icon="inline-start" />
            {children}
        </Button>
    );
}

/** A button between two items that adds one there, named after the item it follows. */
export function AddBetween({ label, onClick }: { label: string; onClick: () => void }) {
    return (
        <div className="flex justify-center pt-3">
            <ItemButton label={label} onClick={onClick}>
                <PlusIcon />
            </ItemButton>
        </div>
    );
}

export function ItemButton({
    label,
    disabled,
    onClick,
    children,
}: {
    label: string;
    disabled?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            title={label}
            disabled={disabled}
            onClick={onClick}
        >
            {children}
        </Button>
    );
}

/**
 * The store of the item at `path`, such as `members.0`, whose `children` fill it: its values, which its entries show
 * as its record, what its fields' conditions make of them, and the errors under its path. Its fields `write` the item
 * back into the list, with the values of the fields that derive theirs from the one written and still follow it, as
 * those whose value is the one they would derive. A disabled list disables them all. A wizard among the children
 * validates its steps' fields under their paths, such as `members.0.name`. The list's extra item actions run on the
 * item: they set its fields, or copy one of its values.
 */
export function itemStore(
    store: FormStore,
    children: AnyComponent[],
    path: string,
    item: Item,
    disabled: boolean,
    t: Translator,
    write: (item: Item) => void,
): FormStore {
    const fields = shownFields(children, store.operation);
    const { states, unsettled, values } = resolveForm(fields, item, store.operation);
    const prefix = `${path}.`;
    const errors = Object.fromEntries(
        Object.entries(store.errors).flatMap(([key, message]) =>
            key.startsWith(prefix) ? [[key.slice(prefix.length), message]] : [],
        ),
    );
    const validate = store.validate;
    const setValue = (name: string, value: FormDataConvertible) =>
        write({
            ...item,
            ...derivedValues(fields, followers(fields, item), name, { ...item, [name]: value }),
            [name]: value,
        });
    const isLocked = (name: string) => disabled || !!states.get(name)?.disabled || !!states.get(name)?.hidden;
    return {
        ...store,
        components: children,
        record: item,
        fields,
        values: item,
        states: disabled ? new Map([...states].map(([name, state]) => [name, { ...state, disabled: true }])) : states,
        submitted: values,
        errors: { ...Object.fromEntries(unsettled.map((name) => [name, t('forms.unsettled')])), ...errors },
        setValue,
        validate:
            validate &&
            ((only, onValid) =>
                validate(
                    only.map((name) => prefix + name),
                    onValid,
                )),
        actionState: (action) => {
            const transform = action.transform;
            if (!transform) return undefined;
            if (transform.type === 'copy') return {};
            return store.operation === 'view' ? undefined : { disabled: isLocked(transform.field) };
        },
        runAction: (action) => {
            if (!action.transform) return;
            runTransform(action.transform, {
                fields,
                values: item,
                isLocked,
                setValue,
                copied: (done) => copied(t, done),
            });
        },
        runningAction: null,
    };
}

/** The item's `itemLabel` value, or its position. */
function itemHeading(t: Translator, item: Item, itemLabel: string | null | undefined, index: number) {
    const value = itemLabel ? item[itemLabel] : undefined;
    return (typeof value === 'string' && value.trim() !== '') || typeof value === 'number'
        ? String(value)
        : t('forms.fields.repeater.item', { position: index + 1 });
}

let lastKey = 0;

export function newKey() {
    lastKey += 1;
    return `item-${lastKey}`;
}

/**
 * A key per item, which follows it as items move, and the keys of the items the field started with. A list that
 * changes length without the field, such as a reset one, takes new keys.
 */
export function useItemKeys(count: number) {
    const [keys, setKeys] = useState(() => Array.from({ length: count }, newKey));
    const [initial] = useState(() => new Set(keys));
    if (keys.length !== count) {
        const fresh = Array.from({ length: count }, newKey);
        setKeys(fresh);
        return [fresh, setKeys, initial] as const;
    }
    return [keys, setKeys, initial] as const;
}

export function swap<T>(list: T[], index: number, to: number) {
    const next = [...list];
    [next[index], next[to]] = [next[to], next[index]];
    return next;
}

export function insert<T>(list: T[], index: number, value: T) {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

export function remove<T>(list: T[], index: number) {
    return list.filter((_, at) => at !== index);
}
