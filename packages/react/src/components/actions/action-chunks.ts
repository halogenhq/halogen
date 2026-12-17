import type { Action } from '@halogenhq/core';
import { builtinName } from '@/components/actions/builtin-actions';
import { preload } from '@/components/form/form-chunks';

// What the actions open, each from a chunk of its own: a list that the user only reads loads none of them.
export const chunks = {
    confirmation: () => import('@/components/actions/confirmation-modal'),
    form: () => import('@/components/actions/form-modal'),
    view: () => import('@/components/actions/record-view-modal'),
    // It brings the CSV reader and the mapping form.
    import: () => import('@/components/import-dialog'),
    export: () => import('@/components/export-dialog'),
    // It brings the form renderer, for a dialog that asks for options.
    transferOptions: () => import('@/components/transfer-options'),
};

// Whether the modal of `action` has a form or content, rather than a question alone.
export function hasForm(action: Action) {
    return Boolean(action.schema?.length || action.modalContent || action.extraFooterActions?.length);
}

// Whether `action` opens a modal before it runs: it asks for confirmation, or its modal has fields, content, footer
// actions or anything else that it shows of the record. An action that shows its page in a modal opens that instead.
export function opensModal(action: Action) {
    return Boolean(action.inModal || action.requiresConfirmation || hasForm(action) || action.recordModal);
}

// `action` as an address names it: a link runs nothing, so an action without a modal asks for confirmation.
export function linkedAction(action: Action): Action {
    return opensModal(action) ? action : { ...action, requiresConfirmation: true };
}

// Starts the code of what `action` opens, with its fields' controls.
export function startAction(action: Action) {
    const builtin = builtinName(action);
    if (builtin === 'import' || builtin === 'export') return void chunks[builtin]();
    if (!opensModal(action)) return;
    if (action.inModal) return void chunks.view();
    void (hasForm(action) ? chunks.form() : chunks.confirmation());
    preload(action.schema ?? [], 'create');
}

// For the trigger of `action`: its code starts as a pointer presses the trigger or the focus reaches it, so that the
// click finds it on its way.
export function startsAction(action: Action) {
    const start = () => startAction(action);
    return { onPointerDown: start, onFocus: start };
}
