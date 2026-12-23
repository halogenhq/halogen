import { AlertDialogAction, AlertDialogCancel } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { useTranslator } from '@/lib/i18n';

type Props = { open: boolean; onKeep: () => void; onDiscard: () => void };

// Asks before a modal closes, or a visit leaves the page, with the changes of a form.
export function DiscardDialog({ open, onKeep, onDiscard }: Props) {
    const t = useTranslator();
    return (
        <AlertDialog open={open} onOpenChange={(next) => !next && onKeep()}>
            <AlertDialogContent data-halogen-modal="" className="modal">
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('actions.modal.unsaved.heading')}</AlertDialogTitle>
                    <AlertDialogDescription>{t('actions.modal.unsaved.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('actions.modal.unsaved.keep')}</AlertDialogCancel>
                    <AlertDialogAction variant="destructive" onClick={onDiscard}>
                        {t('actions.modal.unsaved.discard')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
