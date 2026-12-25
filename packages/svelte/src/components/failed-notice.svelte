<script lang="ts">
    import { describeUpdate } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { useIsPanelUpdated } from '@/lib/panel-update';

    // A part of a panel that the server has updated since the page loaded comes with a reload alone.
    let { children, retry }: { children: Snippet; retry: () => void } = $props();
    const t = useTranslator();
    const isUpdated = useIsPanelUpdated();
</script>

<div
    role="alert"
    class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border p-3 text-start text-sm text-muted-foreground"
>
    <div class="min-w-0 wrap-anywhere">
        {#if isUpdated.current}
            <p>{t('errors.updated')}</p>
            <p>{describeUpdate(t)}</p>
        {:else}
            {@render children()}
        {/if}
    </div>
    <Button
        type="button"
        variant="outline"
        size="sm"
        onclick={() => (isUpdated.current ? window.location.reload() : retry())}
    >
        {t(isUpdated.current ? 'errors.actions.reload' : 'errors.actions.retry')}
    </Button>
</div>
