import { isBlankText, type FormValues, type Repeater, type Translator } from '@halogenhq/core';
import { untrack } from 'svelte';
import { useItem, type ListAbilities, type ListEdits, type ListFieldProps } from '@/components/fields/item-list';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store.svelte';
import { useItemContext } from '@/lib/use-item-context.svelte';

export type RowProps = Pick<ListFieldProps<'Repeater'>, 'component' | 'context' | 'id'> & {
    index: number;
    count: number;
    can: ListAbilities;
    edit: ListEdits<FormValues>;
    clone: (index: number) => void;
    itemKey: string;
    // Those of the list's handles, in a list that reorders.
    instructions?: string;
};

export function useRow(row: () => RowProps) {
    const t = useTranslator();
    const { item, error, invalid } = useItem(
        untrack(() => row().context.store),
        () => row().component.name,
        () => row().index,
    );
    const label = useFormSelector(item, (form) => itemLabelOf(form.values, row().component));
    const heading = $derived(headingOf(row().component, row().index, label.current, t));
    const context = useItemContext(
        () => row().context,
        item,
        () => {
            const { id, context, component } = row();
            return { idPrefix: `${id}.`, fieldPath: `${context.fieldPath ?? ''}${component.name}.` };
        },
    );
    return {
        item,
        get error() {
            return error.current;
        },
        get invalid() {
            return invalid.current;
        },
        get heading() {
            return heading;
        },
        get context() {
            return context.current;
        },
    };
}

function itemLabelOf(item: FormValues, { itemLabel }: Repeater) {
    const value = itemLabel ? item[itemLabel] : undefined;
    return (typeof value === 'string' && !isBlankText(value)) || typeof value === 'number' ? String(value) : undefined;
}

// An item without its label yet is "Item 3", which already holds its number, so only a label takes one.
function headingOf({ itemNumbers }: Repeater, index: number, label: string | undefined, t: Translator) {
    if (label === undefined) return t('forms.fields.repeater.item', { position: index + 1 });
    return itemNumbers ? t('forms.fields.repeater.numbered', { position: index + 1, label }) : label;
}
