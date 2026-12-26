<script lang="ts">
    import Trash2Icon from '@lucide/svelte/icons/trash-2';
    import ItemButton from '@/components/fields/item-button.svelte';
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

    let { heading, confirm, onDelete }: { heading: string; confirm: boolean; onDelete: () => void } = $props();
    const t = useTranslator();
    const label = $derived(t('forms.fields.repeater.delete', { label: heading }));
    let open = $state(false);

    function onConfirm() {
        open = false;
        onDelete();
    }
</script>

<ItemButton {label} onclick={() => (confirm ? (open = true) : onDelete())}><Trash2Icon /></ItemButton>
{#if confirm}
    <AlertDialog bind:open container={body}>
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>{t('forms.fields.repeater.confirm_delete', { label: heading })}</AlertDialogTitle>
                <AlertDialogDescription>
                    {t('forms.fields.repeater.confirm_delete_description')}
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                <AlertDialogAction variant="destructive" onclick={onConfirm}>{label}</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
{/if}
