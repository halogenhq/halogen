import type { Action } from '@halogenhq/core';
import { hasForm, opensModal } from '@halogenhq/core/action-run';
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
