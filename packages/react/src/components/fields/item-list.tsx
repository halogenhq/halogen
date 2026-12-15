import {
    copyNotification,
    derivedValues,
    followers,
    itemPatches,
    resolveForm,
    runTransform,
    shownFields,
    type Alignment,
    type Component,
    type FormAction,
    type FormStore,
    type Translator,
} from '@halogenhq/core';
import { inOrder } from '@halogenhq/core/sortable';
import type { FormDataConvertible } from '@inertiajs/core';
import { renderElement, type PartProps } from '@ui-sdk/react/primitive';
import { ArrowDownIcon, ArrowUpIcon, CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormActionTrigger } from '@/components/fields/form-action-trigger';
import type { Item } from '@/components/fields/repeater';
import { SortableHandle, SortableItem, SortableList } from '@/components/fields/sortable';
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
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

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
        withoutAdding?: boolean;
        withoutDeleting?: boolean;
        withoutReordering?: boolean;
        reorderableWithButtons?: boolean;
        cloneable?: boolean;
    },
    disabled: boolean,
    full: boolean,
): ListAbilities {
    const reorder = !disabled && !component.withoutReordering;
    return {
        add: !disabled && !component.withoutAdding && !full,
        delete: !disabled && !component.withoutDeleting,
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
                <AlertDialogContent className="modal">
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {t('forms.fields.repeater.confirm_delete', { label: heading })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {t('forms.fields.repeater.confirm_delete_description')}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel className={cn('h-control', controlSurface)}>
                            {t('actions.cancel')}
                        </AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            className="h-control"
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
            className={cn('h-control-sm w-fit', addAlignment(alignment), controlSurface)}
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
 * as its record, what its fields' conditions and the live fields' patches under its path make of them, and the errors
 * under its path. Its fields `write` the item back into the list, with the values of the fields that derive theirs
 * from the one written and still follow it, as those whose value is the one they would derive. A disabled list
 * disables them all. A wizard among the children validates its steps' fields under their paths, such as
 * `members.0.name`, and a live field sends the form's state under its own, which the server answers by that path, as
 * a list among the children moves its items' patches under it. The list's extra item actions run on the item: they
 * set its fields, or copy one of its values.
 */
export function itemStore(
    store: FormStore,
    children: Component[],
    path: string,
    item: Item,
    disabled: boolean,
    t: Translator,
    write: (item: Item) => void,
): FormStore {
    const fields = shownFields(children, store.operation);
    const patches = itemPatches(store.patches, path);
    const { states, unsettled, values } = resolveForm(fields, item, store.operation, patches);
    const prefix = `${path}.`;
    const { updateState, flushState } = store;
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
        patches,
        updateState: updateState && ((name, wait) => updateState(prefix + name, wait)),
        flushState: flushState && ((name) => flushState(prefix + name)),
        moveItems: (list, from) => store.moveItems(prefix + list, from),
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
                copied: (done) => void toast(copyNotification(t, done)),
            });
        },
        runningAction: null,
    };
}

let lastKey = 0;

function newKey() {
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

function swap<T>(list: T[], index: number, to: number) {
    const next = [...list];
    [next[index], next[to]] = [next[to], next[index]];
    return next;
}

function insert<T>(list: T[], index: number, value: T) {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

export function remove<T>(list: T[], index: number) {
    return list.filter((_, at) => at !== index);
}
