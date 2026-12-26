import type { Action, Translator } from '@halogenhq/core';
import { postRun } from '@halogenhq/core/action-run';
import type { ActionModalProps } from '@/components/actions/action-modal';
import { toast } from '@/lib/toast';

// A small modal is centred, and any other keeps its header at the start and its buttons at the end.
export function alignmentOf(action: Action) {
    return action.modalWidth === 'sm'
        ? { header: 'items-center text-center', footer: 'justify-center' }
        : { header: '', footer: 'justify-end' };
}

// The page shows the outcome at once, so the modal closes as the run starts.
export function optimistically(
    { action, url, slug, options }: Pick<ActionModalProps, 'action' | 'url' | 'slug' | 'options'>,
    close: () => void,
    t: Translator,
) {
    postRun(action, url, { slug, t, notify: toast }, options, { onSend: close });
}
