import {
    type FieldConflict,
    type FormField,
    isObject,
    isRelatedRecord,
    shownFields,
    type Translator,
} from '@halogenhq/core';
import { codeName } from '@halogenhq/core/codes';
import type { FormDataConvertible } from '@inertiajs/core';
import { MergeDialog } from '@/components/form/merge-dialog';
import { useLanguage, useTranslator } from '@/lib/i18n';

type Props = {
    conflicts: FieldConflict[];
    // Takes their values of the fields that `theirs` names, and this form's of the others.
    onResolve: (theirs: string[]) => void;
    // Keeps this form's values, without saving.
    onDismiss: () => void;
    // Choosing saves the form after a save that another overtook, and otherwise only applies the choice.
    saves?: boolean;
};

// Render it only while there are conflicts, so that each set of them starts with this form's values chosen.
export function ConflictDialog({ conflicts, onResolve, onDismiss, saves = true }: Props) {
    const t = useTranslator();
    const language = useLanguage();
    return (
        <MergeDialog
            id="conflict"
            heading={t('forms.conflict.heading')}
            description={t('forms.conflict.description')}
            fields={conflicts.map(({ field, mine, theirs }) => ({
                name: field.name,
                label: field.label,
                current: display(field, mine, language, t),
                other: display(field, theirs, language, t),
            }))}
            sides={{
                current: t('forms.conflict.mine'),
                other: t('forms.conflict.theirs'),
            }}
            initial="current"
            confirm={t(saves ? 'actions.save' : 'realtime.apply')}
            cancel={t('forms.conflict.keep_editing')}
            onConfirm={onResolve}
            onDismiss={onDismiss}
        />
    );
}

function display(field: FormField, value: FormDataConvertible, language: string, t: Translator): string {
    if (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0)) {
        return t('values.empty');
    }
    if (typeof value === 'boolean') return t(value ? 'values.true' : 'values.false');
    if (isRelatedRecord(field) && isObject(value)) {
        return shownFields(field.children)
            .filter((own) => value[own.name] !== undefined)
            .map((own) => `${own.label}: ${display(own, value[own.name] as FormDataConvertible, language, t)}`)
            .join(', ');
    }
    const options = 'options' in field ? (field.options ?? []) : [];
    const source = 'optionsSource' in field ? field.optionsSource : undefined;
    const label = (value: unknown) =>
        options.find((option) => option.value === String(value))?.label ??
        (source ? codeName(source.kind, String(value), language, source.codes) : String(value));
    if (Array.isArray(value)) return value.map(label).join(', ');
    if (typeof value === 'object') return JSON.stringify(value);
    return label(value);
}
