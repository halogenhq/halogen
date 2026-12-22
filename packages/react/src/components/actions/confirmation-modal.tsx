import { colorClass } from '@halogenhq/core';
import { postRun } from '@halogenhq/core/action-run';
import { useRef, useState } from 'react';
import { succeeded, type ModalProps } from '@/components/actions/action-modal';
import { alignmentOf, ModalIcon, modalText, optimistically } from '@/components/actions/action-modal-header';
import { controlSurface } from '@/components/fields/control-state';
import { PendingLabel } from '@/components/submit-button';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';
import { toast } from '@/lib/toast';

// The focus starts on the heading of a danger action, so that Enter never deletes what the user hasn't read yet. It
// stays a centred card on a phone, where a form's modal is a sheet: UI SDK's alert dialog never presents as one.
export function ConfirmationModal(props: ModalProps) {
    const { action, url, slug, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const [processing, setProcessing] = useState(false);
    const heading = useRef<HTMLHeadingElement>(null);
    const submit = useRef<HTMLButtonElement>(null);
    const text = modalText(action, options, t, loaded.modal);
    const alignment = alignmentOf(action);
    const danger = action.color === 'danger';
    const run = () =>
        options.optimistic
            ? optimistically(props, t)
            : postRun(
                  url,
                  { slug, t, notify: toast },
                  { ...options, onSuccess: () => succeeded(props) },
                  setProcessing,
              );
    return (
        <AlertDialog
            open={open}
            onOpenChange={(next) => !processing && onOpenChange(next)}
            onOpenChangeComplete={(next) => !next && onClosed()}
        >
            <AlertDialogContent
                data-halogen-modal=""
                className={cn('modal', modalWidth(action.modalWidth, 'md'))}
                initialFocus={() => (danger ? heading.current : submit.current)}
                finalFocus={finalFocus}
            >
                <AlertDialogHeader className={alignment.header}>
                    <AlertDialogTitle ref={heading} tabIndex={-1} className="leading-snug outline-none">
                        <ModalIcon action={action} />
                        {text.heading}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {text.description ?? t('actions.modal.confirmation')}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter className={alignment.footer}>
                    <AlertDialogCancel disabled={processing} className={cn('h-control', controlSurface)}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={cn('relative h-control', colorClass(action.color ?? 'primary', 'solid'))}
                        disabled={processing || loaded.loading}
                        aria-busy={processing || loaded.loading || undefined}
                        onClick={run}
                    >
                        <PendingLabel pending={processing || loaded.loading}>{text.submit}</PendingLabel>
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
