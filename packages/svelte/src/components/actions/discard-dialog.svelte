<script lang="ts">
    import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
    import {
        AlertDialog,
        AlertDialogDescription,
        AlertDialogFooter,
        AlertDialogHeader,
        AlertDialogTitle,
    } from '@/components/ui/alert-dialog';
    import { useTranslator } from '@/lib/i18n';

    // Asks before a modal closes, or a visit leaves the page, with the changes of a form.
    let { open, onKeep, onDiscard }: { open: boolean; onKeep: () => void; onDiscard: () => void } = $props();
    const t = useTranslator();

    function change(next: boolean) {
        if (!next) onKeep();
    }
</script>

<AlertDialog bind:open={() => open, change}>
    <AlertDialogContent>
        <AlertDialogHeader>
            <AlertDialogTitle>{t('actions.modal.unsaved.heading')}</AlertDialogTitle>
            <AlertDialogDescription>{t('actions.modal.unsaved.description')}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
            <AlertDialogCancel>{t('actions.modal.unsaved.keep')}</AlertDialogCancel>
            <AlertDialogAction variant="destructive" onclick={() => onDiscard()}>
                {t('actions.modal.unsaved.discard')}
            </AlertDialogAction>
        </AlertDialogFooter>
    </AlertDialogContent>
</AlertDialog>
