import { afterVisits } from '@halogenhq/core';
import {
    AlertDialog,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { AlertDialogAction, AlertDialogCancel } from '@/components/patterns/alert-dialog';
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
}) {
    const t = useTranslator();
    return (
        <AlertDialog open={props.open} onOpenChange={(open) => !open && props.onClose()} container={body}>
            <AlertDialogContent data-halogen-modal="" className="modal">
                <AlertDialogHeader>
                    <AlertDialogTitle>{props.title}</AlertDialogTitle>
                    {props.description && <AlertDialogDescription>{props.description}</AlertDialogDescription>}
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        variant={props.danger ? 'destructive' : 'default'}
                        onClick={() => {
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
