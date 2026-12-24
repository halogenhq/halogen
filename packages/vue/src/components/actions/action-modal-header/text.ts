import type { Action, ActionModal, Translator } from '@halogenhq/core';
import { postRun, type RunOptions } from '@halogenhq/core/action-run';
import type { ActionModalProps } from '@/components/actions/action-modal';
import { actionLabel } from '@/components/actions/builtin-actions';
import { toast } from '@/lib/toast';

// A small modal is centred, and any other keeps its header at the start and its buttons at the end.
export function alignmentOf(action: Action) {
    return action.modalWidth === 'sm'
        ? { header: 'items-center text-center', footer: 'justify-center' }
        : { header: '', footer: 'justify-end' };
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

// The page shows the outcome at once, so the modal closes as the run starts.
export function optimistically(
    { url, slug, options }: Pick<ActionModalProps, 'url' | 'slug' | 'options'>,
    close: () => void,
    t: Translator,
) {
    close();
    postRun(url, { slug, t, notify: toast }, options);
}
