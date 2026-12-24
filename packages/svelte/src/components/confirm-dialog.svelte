<script lang="ts">
    import { afterVisits } from '@halogenhq/core';
    import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
    import {
        AlertDialog,
        AlertDialogDescription,
        AlertDialogFooter,
        AlertDialogHeader,
        AlertDialogTitle,
    } from '@/components/ui/alert-dialog';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';

    let {
        open = $bindable(),
        title,
        description,
        submit,
        danger = false,
        onConfirm,
    }: {
        open: boolean;
        title: string;
        description?: string;
        submit: string;
        danger?: boolean;
        // Runs after the visits in flight, which it would otherwise cancel.
        onConfirm: () => void;
    } = $props();
    const t = useTranslator();

    function confirm() {
        const run = onConfirm;
        void afterVisits().then(run);
        open = false;
    }
</script>

<AlertDialog bind:open container={body}>
    <AlertDialogContent>
        <AlertDialogHeader>
            <AlertDialogTitle>{title}</AlertDialogTitle>
            {#if description}<AlertDialogDescription>{description}</AlertDialogDescription>{/if}
        </AlertDialogHeader>
        <AlertDialogFooter>
            <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
            <AlertDialogAction variant={danger ? 'destructive' : 'default'} onclick={confirm}>
                {submit}
            </AlertDialogAction>
        </AlertDialogFooter>
    </AlertDialogContent>
</AlertDialog>
