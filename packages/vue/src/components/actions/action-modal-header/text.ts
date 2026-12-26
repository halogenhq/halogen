import type { Action, Translator } from '@halogenhq/core';
import { postRun } from '@halogenhq/core/action-run';
import type { ModalProps } from '@/components/actions/action-modal';
import { toast } from '@/lib/toast';

// A small modal is centred, and any other keeps its header at the start and its buttons at the end.
export function alignmentOf(action: Action) {
    return action.modalWidth === 'sm'
        ? { header: 'items-center text-center', footer: 'justify-center' }
        : { header: '', footer: 'justify-end' };
}

// The page shows the outcome at once, so the modal closes as the run starts.
export function optimistically(
    { action, url, slug, options, loaded }: Pick<ModalProps, 'action' | 'url' | 'slug' | 'options' | 'loaded'>,
    close: () => void,
    t: Translator,
) {
    postRun(action, url, { slug, t, notify: toast }, options, { onSend: close, signal: loaded.signal });
}
