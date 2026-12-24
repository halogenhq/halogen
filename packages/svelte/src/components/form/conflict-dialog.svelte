<script lang="ts">
    import { isObject, isRelatedRecord, shownFields, type FieldConflict, type FormField } from '@halogenhq/core';
    import { codeName } from '@halogenhq/core/codes';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { useLanguage, useTranslator } from '@/lib/i18n';
    import MergeDialog from './merge-dialog.svelte';

    // Render it only while there are conflicts, so that each set of them starts with this form's values chosen.
    let {
        conflicts,
        saves = true,
        onResolve,
        onDismiss,
    }: {
        conflicts: FieldConflict[];
        // Choosing saves the form after a save that another overtook, and otherwise only applies the choice.
        saves?: boolean;
        // Takes their values of the fields that `theirs` names, and this form's of the others.
        onResolve: (theirs: string[]) => void;
        // Keeps this form's values, without saving.
        onDismiss: () => void;
    } = $props();
    const t = useTranslator();
    const language = useLanguage();

    function display(field: FormField, value: FormDataConvertible): string {
        if (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0)) {
            return t('values.empty');
        }
        if (typeof value === 'boolean') return t(value ? 'values.true' : 'values.false');
        if (isRelatedRecord(field) && isObject(value)) {
            return shownFields(field.children)
                .filter((own) => value[own.name] !== undefined)
                .map((own) => `${own.label}: ${display(own, value[own.name] as FormDataConvertible)}`)
                .join(', ');
        }
        const options = 'options' in field ? (field.options ?? []) : [];
        const source = 'optionsSource' in field ? field.optionsSource : undefined;
        const label = (value: unknown) =>
            options.find((option) => option.value === String(value))?.label ??
            (source ? codeName(source.kind, String(value), language.current, source.codes) : String(value));
        if (Array.isArray(value)) return value.map(label).join(', ');
        if (typeof value === 'object') return JSON.stringify(value);
        return label(value);
    }
</script>

<MergeDialog
    id="conflict"
    heading={t('forms.conflict.heading')}
    description={t('forms.conflict.description')}
    fields={conflicts.map(({ field, mine, theirs }) => ({
        name: field.name,
        label: field.label,
        current: display(field, mine),
        other: display(field, theirs),
    }))}
    sides={{ current: t('forms.conflict.mine'), other: t('forms.conflict.theirs') }}
    initial="current"
    confirm={t(saves ? 'actions.save' : 'realtime.apply')}
    cancel={t('forms.conflict.keep_editing')}
    onConfirm={onResolve}
    {onDismiss}
/>
