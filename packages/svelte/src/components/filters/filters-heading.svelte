<script lang="ts">
    import type { FilterValue } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    let {
        values,
        onReset,
        children,
        close,
    }: {
        values: Record<string, FilterValue>;
        onReset: () => void;
        // The title.
        children: Snippet;
        // On the heading's row, at its end.
        close?: Snippet;
    } = $props();

    const t = useTranslator();
</script>

<div class="flex min-h-8 items-center gap-2">
    <div class="me-auto">{@render children()}</div>
    {#if Object.keys(values).length > 0}
        <Button class="text-destructive last:-me-2.75" variant="link" size="sm" onclick={onReset}>
            {t('table.filters.reset')}
        </Button>
    {/if}
    {@render close?.()}
</div>
