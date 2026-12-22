import { colorClass } from '@halogenhq/core';
import { postRun } from '@halogenhq/core/action-run';
import { isTypedCount } from '@halogenhq/core/table';
import { useId, useRef, useState } from 'react';
import { succeeded, type ModalProps } from '@/components/actions/action-modal';
import {
    alignmentOf,
    DescriptionSkeleton,
    ModalIcon,
    modalText,
    optimistically,
} from '@/components/actions/action-modal-header';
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
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';
import { toast } from '@/lib/toast';

// The focus starts on the heading of a danger action, so that Enter never deletes what the user hasn't read yet. It
// stays a centred card on a phone, where a form's modal is a sheet: UI SDK's alert dialog never presents as one.
export function ConfirmationModal(props: ModalProps) {
    const { action, url, slug, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const [processing, setProcessing] = useState(false);
    const heading = useRef<HTMLHeadingElement>(null);
    const headingId = useId();
    const typedId = useId();
    const submit = useRef<HTMLButtonElement>(null);
    const text = modalText(action, options, t, loaded.modal);
    const alignment = alignmentOf(action);
    const danger = action.color === 'danger';
    const { countToType } = options;
    const [typed, setTyped] = useState('');
    const isCounted = countToType === undefined || isTypedCount(typed, countToType, locale);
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
            onOpenChangeComplete={(next) => {
                if (next) return;
                setTyped('');
                onClosed();
            }}
        >
            <AlertDialogContent
                data-halogen-modal=""
                className={cn('modal', modalWidth(action.modalWidth, 'md'))}
                initialFocus={() => (danger ? heading.current : submit.current)}
                finalFocus={finalFocus}
                {...(!text.description && { 'aria-describedby': headingId })}
            >
                <AlertDialogHeader className={alignment.header}>
                    <AlertDialogTitle ref={heading} id={headingId} tabIndex={-1} className="leading-snug outline-none">
                        <ModalIcon action={action} />
                        {text.heading}
                    </AlertDialogTitle>
                    {text.description ? (
                        <AlertDialogDescription>{text.description}</AlertDialogDescription>
                    ) : (
                        loaded.loading && <DescriptionSkeleton />
                    )}
                </AlertDialogHeader>
                {countToType !== undefined && (
                    <form
                        onSubmit={(event) => {
                            event.preventDefault();
                            if (isCounted && !processing) run();
                        }}
                    >
                        <Field>
                            <FieldLabel htmlFor={typedId}>
                                {t('table.bulk_delete.type_count', {
                                    number: new Intl.NumberFormat(locale).format(countToType),
                                })}
                            </FieldLabel>
                            <Input
                                id={typedId}
                                className="h-control"
                                inputMode="numeric"
                                autoComplete="off"
                                value={typed}
                                onChange={(event) => setTyped(event.target.value)}
                            />
                        </Field>
                    </form>
                )}
                <AlertDialogFooter className={alignment.footer}>
                    <AlertDialogCancel disabled={processing} className={cn('h-control', controlSurface)}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={cn('relative h-control', colorClass(action.color ?? 'primary', 'solid'))}
                        disabled={processing || loaded.loading || !isCounted}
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
