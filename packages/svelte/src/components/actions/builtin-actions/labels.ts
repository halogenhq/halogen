import {
    builtinLabel,
    builtinName,
    type Action,
    type BuiltinActionName,
    type MessageKey,
    type Translator,
} from '@halogenhq/core';

// On the selected records.
const BULK_LABELS: Partial<Record<BuiltinActionName, MessageKey>> = {
    delete: 'table.selection.delete',
    restore: 'table.selection.restore',
    'force-delete': 'table.selection.force_delete',
};

// A built-in action's label is in the panel's own words, a create's with `modelLabel`, unless the host words it.
export function actionLabel(action: Action, t: Translator, bulk = false, modelLabel?: string) {
    const label = builtinLabel(action, t, modelLabel);
    if (label === undefined) return action.label;
    const key = bulk && BULK_LABELS[builtinName(action)!];
    return key ? t(key) : label;
}

// The heading of what the built-in action opens when the host words the action, or none.
export function recordHeading(action: Action, t: Translator, record?: string, modelLabel?: string) {
    if (action.modalHeading) return action.modalHeading;
    if (builtinLabel(action, t, modelLabel) !== undefined) return undefined;
    const { label } = action;
    return record === undefined ? label : t('actions.modal.heading_record', { label, record });
}
