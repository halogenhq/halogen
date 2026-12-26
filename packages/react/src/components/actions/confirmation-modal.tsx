import { colorClass, modalWidth } from '@halogenhq/core';
import { modalText } from '@halogenhq/core/action-items';
import { postRun } from '@halogenhq/core/action-run';
import { isTypedCount } from '@halogenhq/core/table';
import { useId, useRef, useState } from 'react';
import { succeeded, type ModalProps } from '@/components/actions/action-modal';
import { alignmentOf, DescriptionSkeleton, ModalIcon, optimistically } from '@/components/actions/action-modal-header';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// The focus starts on Cancel for a danger action, so that Enter never deletes what the user hasn't read yet.
export function ConfirmationModal(props: ModalProps) {
    const { action, url, slug, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const [processing, setProcessing] = useState(false);
    const cancel = useRef<HTMLButtonElement>(null);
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
                  action,
                  url,
                  { slug, t, notify: toast },
                  { ...options, onSuccess: () => succeeded(props) },
                  { onProcessing: setProcessing, signal: loaded.signal },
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
                className={modalWidth(action.modalWidth, 'md')}
                initialFocus={() => (danger ? cancel.current : submit.current)}
                finalFocus={finalFocus}
                {...(!text.description && { 'aria-describedby': headingId })}
            >
                <AlertDialogHeader className={alignment.header}>
                    <AlertDialogTitle id={headingId} className="leading-snug">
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
                                className="h-8"
                                inputMode="numeric"
                                autoComplete="off"
                                value={typed}
                                onChange={(event) => setTyped(event.target.value)}
                            />
                        </Field>
                    </form>
                )}
                <AlertDialogFooter className={alignment.footer}>
                    <AlertDialogCancel ref={cancel} disabled={processing}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={action.color ? colorClass(action.color, 'solid') : undefined}
                        pending={processing || loaded.loading}
                        disabled={!isCounted}
                        onClick={run}
                    >
                        {text.submit}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
