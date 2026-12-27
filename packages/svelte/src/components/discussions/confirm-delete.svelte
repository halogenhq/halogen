<script lang="ts">
    import { focusMessage } from '@halogenhq/core/discussions';
    import { onMount, tick } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // Asks in the place of the actions of the message of `id`.
    let { id, onDelete, onCancel }: { id: string; onDelete?: () => void; onCancel: () => void } = $props();
    const t = useTranslator();
    const question = $props.id();
    let group: HTMLElement;
    onMount(() => group.querySelector<HTMLElement>('[data-cancel]')?.focus());

    async function cancel() {
        const message = id;
        onCancel();
        await tick();
        focusMessage(message, 'delete');
    }
</script>

<div class="flex flex-wrap gap-1" role="group" aria-labelledby={question} bind:this={group}>
    <span class="self-center text-xs text-muted-foreground" id={question}>{t('discussions.delete_confirm')}</span>
    <Button variant="destructive" size="xs" onclick={onDelete}>{t('discussions.delete')}</Button>
    <Button variant="ghost" size="xs" data-cancel="" onclick={cancel}>{t('discussions.composer.cancel')}</Button>
</div>
