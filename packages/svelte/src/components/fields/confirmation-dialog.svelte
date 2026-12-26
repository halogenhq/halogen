<script lang="ts">
    import { colorClass, type FormAction } from '@halogenhq/core';
    import { actionLabel } from '@halogenhq/core/action-items';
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

    // Drawn as a record action's confirmation: the focus starts on Cancel of a danger action, so that Enter never runs
    // what the user hasn't read yet.
    let {
        action,
        open = $bindable(),
        onConfirm,
    }: { action: FormAction; open: boolean; onConfirm: () => void } = $props();
    const t = useTranslator();
    const id = $props.id();
    const label = $derived(actionLabel(action, t));

    const initialFocus = () => document.getElementById(`${id}-${action.color === 'danger' ? 'cancel' : 'submit'}`);
</script>

<AlertDialog bind:open container={body}>
    <AlertDialogContent {initialFocus} {...action.modalDescription ? {} : { 'aria-describedby': `${id}-heading` }}>
        <AlertDialogHeader>
            <AlertDialogTitle id={`${id}-heading`}>{action.modalHeading ?? label}</AlertDialogTitle>
            {#if action.modalDescription}
                <AlertDialogDescription>{action.modalDescription}</AlertDialogDescription>
            {/if}
        </AlertDialogHeader>
        <AlertDialogFooter>
            <AlertDialogCancel id={`${id}-cancel`}>{t('actions.cancel')}</AlertDialogCancel>
            <AlertDialogAction
                id={`${id}-submit`}
                class={action.color ? colorClass(action.color, 'solid') : undefined}
                onclick={onConfirm}
            >
                {action.modalSubmitActionLabel ?? label}
            </AlertDialogAction>
        </AlertDialogFooter>
    </AlertDialogContent>
</AlertDialog>
