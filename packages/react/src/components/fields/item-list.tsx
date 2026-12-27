import { changeField, hasError, type FormAction, type FormSnapshot, type FormStore } from '@halogenhq/core';
import type { ListAbilities } from '@halogenhq/core/list-fields';
import { inOrder } from '@halogenhq/core/sortable';
import type { FormDataConvertible } from '@inertiajs/core';
import { renderElement, type PartProps } from '@ui-sdk/react/primitive';
import { CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
import { FormActionTrigger } from '@/components/fields/form-action-trigger';
import { useShownActions } from '@/components/fields/form-actions';
import { ItemButton } from '@/components/fields/item-button';
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
import { SortableButtons, SortableItem, SortableList } from '@/components/fields/sortable';
import type { FormContext, ListComponent } from '@/components/form/form-field';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/patterns/button';
import { useFormSelector } from '@/hooks/use-form-store';
import { useItemFocus } from '@/hooks/use-item-focus';
import { useOfferBack } from '@/hooks/use-offer-back';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type ListFieldProps<Name extends ListComponent['component']> = {
    component: Extract<ListComponent, { component: Name }>;
    context: FormContext;
    id: string;
    error?: string;
    disabled: boolean;
};

export type ListEdits<T> = {
    // Answers the item's key.
    insert: (index: number, item: T) => string;
    // `heading` names the item in the toast that offers it back.
    remove: (index: number, heading: string) => void;
    // `order` is a move's order of the items' keys.
    reorder: (order: string[]) => void;
};

// A change reads the items as it is made, since the list draws again only as they come, go or move, and writes them with
// their keys, which follow them.
function listEdits<T extends FormDataConvertible>(
    store: FormStore,
    field: ListComponent,
    keys: string[],
    setKeys: (keys: string[]) => void,
): Omit<ListEdits<T>, 'remove'> & { remove: (index: number) => void } {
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
        insert: (index, item) => {
            const key = newKey();
            write(insert(items(), index, item), insert(keys, index, key));
            return key;
        },
        remove: (index) => write(remove(items(), index), remove(keys, index)),
        reorder: (order) => write(inOrder(items(), keys, order), order),
    };
}

// The edits, with the focus that follows an item as it comes or goes, and a deleted item offered back.
export function useListEdits<T extends FormDataConvertible>(
    store: FormStore,
    field: ListComponent,
    keys: string[],
    setKeys: (keys: string[]) => void,
) {
    const edits = listEdits<T>(store, field, keys, setKeys);
    const { root, focusAdded, focusAfter } = useItemFocus(keys);
    const offerBack = useOfferBack<T>((index, item) => focusAdded(edits.insert(Math.min(index, keys.length), item)));
    const edit: ListEdits<T> = {
        ...edits,
        insert: (index, item) => {
            const key = edits.insert(index, item);
            focusAdded(key);
            return key;
        },
        remove: (index, heading) => {
            const item = itemsOf(store.getSnapshot(), field.name)[index] as T;
            focusAfter(index);
            edits.remove(index);
            offerBack(index, item, heading);
        },
    };
    return [edit, root] as const;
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

type ItemListProps = {
    keys: string[];
    reorderable: boolean;
    onReorder: (order: string[]) => void;
    orientation?: 'vertical' | 'grid';
    className?: string;
    style?: CSSProperties;
    // Renders the list as another element, such as a table's body.
    render?: ReactElement;
    children: (index: number, key: string, sortable: boolean) => ReactNode;
};

// In the order that a move shows.
export function ItemList({ keys, reorderable, onReorder, orientation, children, ...props }: ItemListProps) {
    if (!reorderable) {
        const items = keys.map((key, index) => children(index, key, false));
        return renderElement('div', { className: props.className, style: props.style, children: items }, props.render);
    }
    return (
        <SortableList
            keys={keys}
            onReorder={onReorder}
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
    if (sortable) return <SortableItem value={value} data-item="" {...props} />;
    const { render, className, children, ...rest } = props;
    return renderElement(
        'div',
        {
            ...rest,
            'data-item': '',
            className: typeof className === 'string' ? className : undefined,
            children: typeof children === 'function' ? null : children,
        },
        render,
    );
}

// A table's row folds the moves into a menu, unless the rows stack or the table is wide.
const FOLDS = { buttons: '@xl/rows:@max-5xl/rows:hidden', menu: '@max-xl/rows:hidden @5xl/rows:hidden' };

export function ItemActions({
    itemKey,
    index,
    heading,
    can,
    edit,
    clone,
    confirm,
    inTable = false,
    before,
}: {
    itemKey: string;
    index: number;
    heading: string;
    can: ListAbilities;
    edit: Pick<ListEdits<never>, 'remove'>;
    // Nothing when the list takes no copy.
    clone?: () => void;
    confirm: boolean;
    inTable?: boolean;
    // Such as a block's Edit.
    before?: ReactNode;
}) {
    const t = useTranslator();
    return (
        <>
            {before}
            {can.buttons && (
                <div className={cn('contents', inTable && FOLDS.buttons)}>
                    <SortableButtons value={itemKey} label={heading} />
                </div>
            )}
            {can.clone && clone && (
                <ItemButton label={t('forms.fields.repeater.clone', { label: heading })} onClick={clone}>
                    <CopyIcon />
                </ItemButton>
            )}
            {can.delete && (
                <DeleteButton heading={heading} confirm={confirm} onDelete={() => edit.remove(index, heading)} />
            )}
            {can.buttons && inTable && (
                <div className={FOLDS.menu}>
                    <MovesMenu title={heading}>
                        <SortableMoves value={itemKey} />
                    </MovesMenu>
                </div>
            )}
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
            <AlertDialog open={open} onOpenChange={setOpen} container={body}>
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

export function AddButton({ id, onClick, children }: { id?: string; onClick: () => void; children: ReactNode }) {
    return (
        <Button type="button" variant="outline" size="sm" className="w-fit" id={id} data-item-add="" onClick={onClick}>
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

function insert<T>(list: T[], index: number, value: T) {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

function remove<T>(list: T[], index: number) {
    return list.filter((_, at) => at !== index);
}
