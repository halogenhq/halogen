import type { FormValues } from '@halogenhq/core';
import { itemHeading, itemLabel, type ListAbilities, type ListEdits } from '@halogenhq/core/list-fields';
import { computed } from 'vue';
import { useItem, type ListFieldProps } from '@/components/fields/item-list';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';
import { useItemContext } from '@/lib/use-item-context';

export type RowProps = Pick<ListFieldProps<'Repeater'>, 'component' | 'context' | 'id'> & {
    index: number;
    can: ListAbilities;
    edit: ListEdits<FormValues>;
    clone: (index: number) => void;
    itemKey: string;
    // Those of the list's handles, in a list that reorders.
    instructions?: string;
};

export function useRow(props: Readonly<RowProps>) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const { item, error, invalid } = useItem(
        props.context.store,
        () => props.component.name,
        () => props.index,
    );
    const label = useFormSelector(item, (form) => itemLabel(form.values, props.component, locale.value));
    const heading = computed(() => itemHeading(props.component, props.index, label.value, t));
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
