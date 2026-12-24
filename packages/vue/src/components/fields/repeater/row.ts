import { isBlankText, type FormValues, type Repeater, type Translator } from '@halogenhq/core';
import { computed } from 'vue';
import { useItem, type ListAbilities, type ListEdits, type ListFieldProps } from '@/components/fields/item-list';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';
import { useItemContext } from '@/lib/use-item-context';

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

export function useRow(props: Readonly<RowProps>) {
    const t = useTranslator();
    const { item, error, invalid } = useItem(
        props.context.store,
        () => props.component.name,
        () => props.index,
    );
    const label = useFormSelector(item, (form) => itemLabelOf(form.values, props.component));
    const heading = computed(() => headingOf(props.component, props.index, label.value, t));
    const context = useItemContext(
        () => props.context,
        item,
        () => ({
            idPrefix: `${props.id}.`,
            fieldPath: `${props.context.fieldPath ?? ''}${props.component.name}.`,
        }),
    );
    return { item, error, invalid, heading, context };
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
