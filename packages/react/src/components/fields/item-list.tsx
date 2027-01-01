import { hasError, type FormAction, type FormStore } from '@halogenhq/core';
import { itemKeys, listEdits, type Fold, type ListAbilities, type ListEdits } from '@halogenhq/core/list-fields';
import type { FormDataConvertible } from '@inertiajs/core';
import { renderElement, type PartProps } from '@ui-sdk/react/primitive';
import { CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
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

// The list's edits, with the focus that follows an item as it comes or goes, and a deleted item offered back.
export function useListEdits<T extends FormDataConvertible>(store: FormStore, field: ListComponent, keys: string[]) {
    const edits = listEdits<T>(store, () => field);
    const { root, focusAdded, focusAfter, follow } = useItemFocus(keys);
    const { name } = field;
    useEffect(() => follow(store, () => itemKeys(store.getSnapshot(), name)), [follow, store, name]);
    const offerBack = useOfferBack<T>((index, item) => focusAdded(edits.insert(index, item)));
    const edit: ListEdits<T> = {
        ...edits,
        insert: (index, item) => {
            const key = edits.insert(index, item);
            focusAdded(key);
            return key;
        },
        remove: (index, heading) => {
            focusAfter(index);
            offerBack(index, edits.remove(index), heading);
        },
    };
    return [edit, root] as const;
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

export function FoldButtons({ onFold }: { onFold: (fold: Fold) => void }) {
    const t = useTranslator();
    return (
        <div className="flex flex-wrap justify-end gap-1">
            <Button type="button" variant="ghost" size="sm" onClick={() => onFold({ open: false })}>
                {t('forms.fields.repeater.collapse_all')}
            </Button>
            <Button type="button" variant="ghost" size="sm" onClick={() => onFold({ open: true })}>
                {t('forms.fields.repeater.expand_all')}
            </Button>
        </div>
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

// `initial` holds those of the items that the field first drew.
export function useItemKeys(store: FormStore, name: string) {
    const keys = useFormSelector(store, (form) => itemKeys(form, name));
    const [initial] = useState(() => new Set(keys));
    return [keys, initial] as const;
}
