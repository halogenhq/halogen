import type { Action, FormValues } from '@halogenhq/core';
import type { LoadedModal, RunOptions } from '@halogenhq/core/action-run';
import type { UploadOwner } from '@/components/actions/action-runner';

export type ActionModalProps = {
    action: Action;
    url: string;
    // The action's name, as the modal reads its record and uploads under it: a footer action's after its parent's.
    name: string;
    // The resource's URL, or a relation manager's, under which the modal reads its record.
    resourceUrl: string;
    slug: string;
    // Who owns the action, for whose action the modal's file fields upload; without it they upload nothing.
    uploads?: UploadOwner;
    options: RunOptions;
    // Bindable.
    open: boolean;
    // Once the modal has closed and its animation has ended.
    onClosed: () => void;
    // `null` leaves the return to UI SDK when neither the trigger nor its menu is left.
    finalFocus: () => HTMLElement | null;
    // A footer action's: the validated input of the modal that it opened from, which its own modal's fill reads.
    parentInput?: FormValues;
    // A footer action's: shows the server's errors in `parentInput` in the modal that it opened from.
    onInvalid?: (errors: Record<string, string>) => void;
};

// What either modal draws, with what it shows of its record.
export type ModalProps = ActionModalProps & { loaded: LoadedModal };
