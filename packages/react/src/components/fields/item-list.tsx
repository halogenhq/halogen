import {
    changeField,
    hasError,
    type Alignment,
    type FormAction,
    type FormSnapshot,
    type FormStore,
} from '@halogenhq/core';
import { inOrder } from '@halogenhq/core/sortable';
import type { FormDataConvertible } from '@inertiajs/core';
import { renderElement, type PartProps } from '@ui-sdk/react/primitive';
import { ArrowDownIcon, ArrowUpIcon, CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useMemo, useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormActionTrigger } from '@/components/fields/form-action-trigger';
import { useShownActions } from '@/components/fields/form-actions';
import { SortableItem, SortableList } from '@/components/fields/sortable';
import type { FormContext, ListComponent } from '@/components/form/form-field';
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
import { useFormSelector } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type ListFieldProps<Name extends ListComponent['component']> = {
    component: Extract<ListComponent, { component: Name }>;
    context: FormContext;
    id: string;
    error?: string;
    disabled: boolean;
};

// By the list's options, its lock and whether it is full.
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

export type ListEdits<T> = {
    move: (index: number, to: number) => void;
    // Answers the item's key.
    insert: (index: number, item: T) => string;
    remove: (index: number) => void;
    // `order` is a move's order of the items' keys.
    reorder: (order: string[]) => void;
};

// A change reads the items as it is made, since the list draws again only as they come, go or move, and writes them with
// their keys, which follow them.
export function listEdits<T extends FormDataConvertible>(
    store: FormStore,
    field: ListComponent,
    keys: string[],
    setKeys: (keys: string[]) => void,
): ListEdits<T> {
    const items = () => itemsOf(store.getSnapshot(), field.name) as T[];
    const write = (next: T[], nextKeys: string[]) => {
        store.moveItems(
            field.name,
            nextKeys.map((key) => keys.indexOf(key)),
        );
        setKeys(nextKeys);
        changeField(store, field, next);
    };
    return {
        move: (index, to) => write(swap(items(), index, to), swap(keys, index, to)),
        insert: (index, item) => {
            const key = newKey();
            write(insert(items(), index, item), insert(keys, index, key));
            return key;
        },
        remove: (index) => write(remove(items(), index), remove(keys, index)),
        reorder: (order) => write(inOrder(items(), keys, order), order),
    };
}

export function itemsOf({ values }: FormSnapshot, name: string): unknown[] {
    const value = values[name];
    return Array.isArray(value) ? value : [];
}

// The item at `index` as a form of its own, and what the list shows of it around its fields.
export function useItem(store: FormStore, list: string, index: number) {
    const path = `${list}.${index}`;
    return {
        item: store.item(list, index),
        error: useFormSelector(store, (form) => form.errors[path]),
        invalid: useFormSelector(store, (form) => hasError(form.errors, path)),
    };
}

// `idPrefix` starts the ids of the item's controls, such as `members.0.`, and `fieldPath` the paths of its fields.
export function useItemContext(
    context: FormContext,
    item: FormStore,
    idPrefix: string,
    fieldPath: string,
    operation = context.operation,
): FormContext {
    return useMemo(
        () => ({ ...context, store: item, operation, idPrefix, fieldPath, nested: true, fused: false }),
        [context, item, operation, idPrefix, fieldPath],
    );
}

type ItemListProps = {
    keys: string[];
    reorderable: boolean;
    onReorder: (order: string[]) => void;
    // What screen readers call the item.
    labelOf: (index: number) => string;
    orientation?: 'vertical' | 'grid';
    className?: string;
    style?: CSSProperties;
    // Renders the list as another element, such as a table's body.
    render?: ReactElement;
    children: (index: number, key: string, sortable: boolean) => ReactNode;
};

// In the order that a move shows.
export function ItemList({ keys, reorderable, onReorder, labelOf, orientation, children, ...props }: ItemListProps) {
    if (!reorderable) {
        const items = keys.map((key, index) => children(index, key, false));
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
                    return index < 0 ? null : children(index, key, true);
                })
            }
        </SortableList>
    );
}

// A `SortableItem` in a list that reorders, or a plain element.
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

export function ItemActions({
    index,
    count,
    heading,
    can,
    edit,
    clone,
    confirm,
    before,
}: {
    index: number;
    count: number;
    heading: string;
    can: ListAbilities;
    edit: Pick<ListEdits<never>, 'move' | 'remove'>;
    // Nothing when the list takes no copy.
    clone?: () => void;
    confirm: boolean;
    // Such as a block's Edit.
    before?: ReactNode;
}) {
    const t = useTranslator();
    return (
        <>
            {before}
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

// They run on the item.
export function ExtraActions({ actions, item }: { actions: FormAction[]; item: FormStore }) {
    return useShownActions(item, actions).map(({ action, state }) => (
        <FormActionTrigger key={action.name} action={action} state={state} store={item} place="affix" />
    ));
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

export function addAlignment(alignment?: Alignment | null) {
    return ADD_ALIGNMENTS[alignment ?? 'start'];
}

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

// Named after the item that it follows.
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

let lastKey = 0;

function newKey() {
    lastKey += 1;
    return `item-${lastKey}`;
}

// An item's key follows it as items move. A list that changes length without the field, such as a reset one, takes new
// keys.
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

function remove<T>(list: T[], index: number) {
    return list.filter((_, at) => at !== index);
}
