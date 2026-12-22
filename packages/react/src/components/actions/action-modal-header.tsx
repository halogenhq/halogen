import {
    colorClass,
    type Action,
    type ActionModal as RecordModal,
    type Alignment,
    type Translator,
} from '@halogenhq/core';
import { postRun, type RunOptions } from '@halogenhq/core/action-run';
import { TriangleExclamationPointIcon } from 'lucide-react';
import type { ActionModalProps } from '@/components/actions/action-modal';
import { actionLabel } from '@/components/actions/builtin-actions';
import { Icon } from '@/components/icon';
import { cn } from '@/lib/cn';
import { toast } from '@/lib/toast';

// Without a `modalAlignment`, a small modal is centred, and any other keeps its header at the start and its buttons at
// the end.
const ALIGNMENTS: Record<Alignment, { header: string; footer: string }> = {
    start: { header: 'items-start text-start', footer: 'justify-start' },
    center: { header: 'items-center text-center', footer: 'justify-center' },
    end: { header: 'items-end text-end', footer: 'justify-end' },
};

const UNALIGNED = { header: '', footer: 'justify-end' };

export function alignmentOf(action: Action) {
    if (action.modalAlignment) return ALIGNMENTS[action.modalAlignment];
    return action.modalWidth === 'sm' ? ALIGNMENTS.center : UNALIGNED;
}

// Inline in the heading's first line, so it travels with the text whether the header centres it or not: only a
// destructive step warns unless the action sets its own `modalIcon` (U16).
export function ModalIcon({ action }: { action: Action }) {
    if (!action.modalIcon && action.color !== 'danger') return null;
    const color = action.modalIconColor ?? action.color;
    const className = cn(
        'me-2 inline size-5 align-text-bottom',
        color ? colorClass(color, 'text') : 'text-muted-foreground',
    );
    return action.modalIcon ? (
        <Icon name={action.modalIcon} aria-hidden="true" className={className} />
    ) : (
        <TriangleExclamationPointIcon aria-hidden="true" className={className} />
    );
}

// The record's wording wins over the action's, and the action's over the page's.
export function modalText(action: Action, options: RunOptions, t: Translator, modal?: RecordModal) {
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
export function optimistically({ url, slug, options, onOpenChange }: ActionModalProps, t: Translator) {
    onOpenChange(false);
    postRun(url, { slug, t, notify: toast }, options);
}
