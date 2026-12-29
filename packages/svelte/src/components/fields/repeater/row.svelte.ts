import type { FormValues } from '@halogenhq/core';
import { itemHeading, itemLabel, type ListAbilities, type ListEdits } from '@halogenhq/core/list-fields';
import { untrack } from 'svelte';
import { useItem, type ListFieldProps } from '@/components/fields/item-list';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store.svelte';
import { useItemContext } from '@/lib/use-item-context.svelte';

export type RowProps = Pick<ListFieldProps<'Repeater'>, 'component' | 'context' | 'id'> & {
    index: number;
    can: ListAbilities;
    edit: ListEdits<FormValues>;
    clone: (index: number) => void;
    itemKey: string;
    // Those of the list's handles, in a list that reorders.
    instructions?: string;
};

export function useRow(row: () => RowProps) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const { item, error, invalid } = useItem(
        untrack(() => row().context.store),
        () => row().component.name,
        () => row().index,
    );
    const label = useFormSelector(item, (form) => itemLabel(form.values, row().component, locale.current));
    const heading = $derived(itemHeading(row().component, row().index, label.current, t));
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
