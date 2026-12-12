import {
    colorClass,
    type Action,
    type ActionModal as RecordModal,
    type Alignment,
    type Translator,
} from '@halogenhq/core';
import { TriangleExclamationPointIcon } from 'lucide-react';
import { type RunOptions } from '@/components/actions/action-runner';
import { actionLabel } from '@/components/actions/builtin-actions';
import { Icon } from '@/components/icon';
import { AlertDialogMedia } from '@/components/ui/alert-dialog';
import { cn } from '@/lib/cn';

/**
 * The classes of the modal's `modalAlignment`, for its header and for its buttons. Without one, a small modal is
 * centered, and any other keeps its header at the start and its buttons at the end.
 */
const ALIGNMENTS: Record<Alignment, { header: string; footer: string }> = {
    start: { header: 'items-start text-start', footer: 'justify-start' },
    center: { header: 'items-center text-center', footer: 'justify-center' },
    end: { header: 'items-end text-end', footer: 'justify-end' },
};

const UNALIGNED = { header: '', footer: 'justify-end' };

/** The classes that align the modal's header and buttons (see `ALIGNMENTS`). */
export function alignmentOf(action: Action) {
    if (action.modalAlignment) return ALIGNMENTS[action.modalAlignment];
    return action.modalWidth === 'sm' ? ALIGNMENTS.center : UNALIGNED;
}

/**
 * The icon beside the modal's heading: its `modalIcon`, or a danger action's warning sign, in its `modalIconColor` or
 * the action's colour. Any other action shows none unless it sets one, so that only a destructive step warns. A
 * confirmation shows it as the alert dialog's media, beside its heading and description.
 */
export function ModalIcon({ action, media = false }: { action: Action; media?: boolean }) {
    if (!action.modalIcon && action.color !== 'danger') return null;
    const color = action.modalIconColor ?? action.color;
    const className = cn('shrink-0 rounded-full', color ? colorClass(color, 'subtle') : 'bg-muted');
    const icon = action.modalIcon ? (
        <Icon name={action.modalIcon} className="size-5" />
    ) : (
        <TriangleExclamationPointIcon className="size-5" />
    );
    return media ? (
        <AlertDialogMedia className={className} aria-hidden>
            {icon}
        </AlertDialogMedia>
    ) : (
        <span className={cn('inline-flex size-10 items-center justify-center', className)} aria-hidden>
            {icon}
        </span>
    );
}

/**
 * The modal's heading, description and submit label: the page's wording, then the record's, then the action's. Without
 * them, the heading names the action and the record it runs on, a form's modal describes nothing that the heading
 * doesn't say (a confirmation asks whether to go on), and the button says what the action does, by its label.
 */
export function modalText(action: Action, options: RunOptions, t: Translator, modal?: RecordModal) {
    const label = actionLabel(action, t, options.selection !== undefined);
    return {
        heading:
            options.heading ??
            modal?.heading ??
            action.modalHeading ??
            (options.record ? t('actions.modal.heading_record', { label, record: options.record }) : label),
        description: options.description ?? modal?.description ?? action.modalDescription,
        submit: action.modalSubmitActionLabel ?? options.submit ?? actionLabel(action, t),
    };
}
