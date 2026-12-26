import { afterVisits } from '@halogenhq/core';
import { useRef } from 'react';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import { useTranslator } from '@/lib/i18n';
import { body } from '@/lib/body';

export function ConfirmDialog(props: {
    open: boolean;
    onClose: () => void;
    title: string;
    description?: string;
    submit: string;
    danger?: boolean;
    // Runs after the visits in flight, which it would otherwise cancel.
    onConfirm: () => void;
    // What takes the focus as the dialog closes, where a menu that closed opened it or the answer takes that away.
    finalFocus?: (confirmed: boolean) => HTMLElement | null | undefined;
}) {
    const t = useTranslator();
    const confirmed = useRef(false);
    return (
        <AlertDialog
            open={props.open}
            onOpenChange={(open) => {
                confirmed.current = false;
                if (!open) props.onClose();
            }}
            container={body}
        >
            <AlertDialogContent finalFocus={() => props.finalFocus?.(confirmed.current)}>
                <AlertDialogHeader>
                    <AlertDialogTitle>{props.title}</AlertDialogTitle>
                    {props.description && <AlertDialogDescription>{props.description}</AlertDialogDescription>}
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        variant={props.danger ? 'destructive' : 'default'}
                        onClick={() => {
                            confirmed.current = true;
                            void afterVisits().then(props.onConfirm);
                            props.onClose();
                        }}
                    >
                        {props.submit}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
