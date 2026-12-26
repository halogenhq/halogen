<script lang="ts">
    import type { ChangeParts } from '@halogenhq/core/activity';
    import { useTranslator } from '@/lib/i18n';
    import ItemList from './item-list.svelte';

    let { parts }: { parts: ChangeParts } = $props();
    const t = useTranslator();
</script>

{#if parts.kind === 'items'}
    <div class="grid gap-2">
        <ItemList items={parts.items} />
        {#if parts.reordered}<p>{t('activity.items.reordered')}</p>{/if}
    </div>
{:else}
    <ul class="grid gap-0.5 wrap-anywhere">
        {#if parts.added.length > 0}
            <li>{t('activity.items.added', { name: parts.added.join(', ') })}</li>
        {/if}
        {#if parts.removed.length > 0}
            <li class="text-muted-foreground">{t('activity.items.removed', { name: parts.removed.join(', ') })}</li>
        {/if}
    </ul>
{/if}
