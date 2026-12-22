import { afterVisits, colorClass } from '@halogenhq/core';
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
import { useTranslator } from '@/lib/i18n';
import { controlSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';
import { body } from '@/lib/body';

export function ConfirmDialog(props: {
    open: boolean;
    onClose: () => void;
    title: string;
    description: string;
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
                    <AlertDialogDescription>{props.description}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel className={cn('h-control', controlSurface)}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        className={cn('h-control', colorClass(props.danger ? 'danger' : 'primary', 'solid'))}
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
