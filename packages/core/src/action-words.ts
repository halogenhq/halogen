import { builtinLabel, builtinName } from './builtin-actions';
import type { RunOptions } from './action-run';
import type { Action, ActionModal, BuiltinActionName } from './contract.gen';
import type { MessageKey, Translator } from './i18n';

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

// The record's wording wins over the action's, and the action's over the page's.
export function modalText(action: Action, options: RunOptions, t: Translator, modal?: ActionModal) {
    const label = actionLabel(action, t, options.selection !== undefined);
    return {
        heading:
            modal?.heading ??
            action.modalHeading ??
            options.heading ??
            (options.record ? t('actions.modal.heading_record', { label, record: options.record }) : label),
        description: modal?.description ?? action.modalDescription ?? options.description,
        submit: action.modalSubmitActionLabel ?? options.submit ?? actionLabel(action, t),
    };
}
