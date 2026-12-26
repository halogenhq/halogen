import type { Action, FormValues } from '@halogenhq/core';
import { hasForm, type LoadedModal, type RunOptions } from '@halogenhq/core/action-run';
import { router } from '@inertiajs/react';
import { useEffect, useEffectEvent } from 'react';
import { chunks } from '@/components/actions/action-chunks';
import type { UploadOwner } from '@/components/actions/action-runner';
import { Suspense } from '@/components/suspense';
import { useActionModal } from '@/hooks/use-action-modal';
import { lazyExport } from '@/lib/lazy';

const ConfirmationModal = lazyExport(chunks.confirmation, 'ConfirmationModal');
const FormModal = lazyExport(chunks.form, 'FormModal');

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
    open: boolean;
    onOpenChange: (open: boolean) => void;
    // `null` leaves the return to UI SDK when neither the trigger nor its menu is left.
    finalFocus: () => HTMLElement | null;
    onClosed: () => void;
    // A footer action's: the validated input of the modal that it opened from, which its own modal's fill reads.
    parentInput?: FormValues;
    // A footer action's: shows the server's errors in `parentInput` in the modal that it opened from.
    onInvalid?: (errors: Record<string, string>) => void;
};

// What either modal draws, with what it shows of its record.
export type ModalProps = ActionModalProps & { loaded: LoadedModal };

// A modal that depends on its record, or that a deep link opens, reads its record from the `action-modal` endpoint,
// which the server authorizes as the run. The read starts as the modal opens, beside the modal's code rather than after
// it.
export function ActionModal(props: ActionModalProps) {
    const { action, name, resourceUrl, open, options, parentInput, onOpenChange, onInvalid } = props;
    const loaded = useActionModal({
        loads: action.recordModal === true || options.authorize === true,
        resourceUrl,
        action: name,
        key: options.key,
        open,
        parentInput,
        onFailed: () => onOpenChange(false),
        onInvalid,
    });
    // A download action's run sends the browser to its file, which it saves while the page stays: the run is done.
    const downloaded = useEffectEvent(() => succeeded(props));
    useEffect(() => {
        if (!open) return;
        return router.on('location', ({ detail }) => {
            if (!detail.versionChange) downloaded();
        });
    }, [open]);
    const shown = { ...props, open: open && !(options.authorize && loaded.loading), loaded };
    return <Suspense>{hasForm(action) ? <FormModal {...shown} /> : <ConfirmationModal {...shown} />}</Suspense>;
}

export function succeeded({ options, onOpenChange }: ActionModalProps) {
    onOpenChange(false);
    options.onSuccess?.();
}
