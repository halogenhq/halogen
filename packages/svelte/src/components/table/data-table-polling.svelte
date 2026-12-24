<script lang="ts">
    import { readJson, removeStorage, writeJson } from '@halogenhq/core';
    import PauseIcon from '@lucide/svelte/icons/pause';
    import PlayIcon from '@lucide/svelte/icons/play';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { useTranslator } from '@/lib/i18n';
    import { useBrowserState } from '@/lib/use-hydrated.svelte';
    import { usePolling } from '@/lib/use-polling.svelte';

    let {
        interval,
        only,
        reset,
        toggle,
        storageKey,
        held,
    }: {
        // In milliseconds.
        interval: number;
        only: string[];
        // The props of `only` that a reload replaces rather than joins.
        reset?: string[];
        // The browser keeps the viewer's pause under `storageKey` (D22).
        toggle: boolean;
        storageKey: string;
        // As a list that scrolls infinitely holds it back past its first page.
        held: boolean;
    } = $props();
    const t = useTranslator();
    const paused = useBrowserState(
        () => false,
        () => toggle && readJson(storageKey, 'text') === 'paused',
    );

    usePolling(
        untrack(() => interval),
        () => ({ only, reset }),
        () => !paused.current && !held,
    );

    function flip() {
        paused.current = !paused.current;
        if (paused.current) writeJson(storageKey, 'paused', 'text');
        else removeStorage(storageKey);
    }
    const label = $derived(t(paused.current ? 'table.polling.resume' : 'table.polling.pause'));
</script>

{#if toggle}
    <Tooltip>
        <TooltipTrigger>
            {#snippet render({ props, state, children })}
                <Button variant="outline" size="icon" aria-label={label} {...props} onclick={flip}>
                    {@render children?.(state)}
                </Button>
            {/snippet}
            {#if paused.current}
                <PlayIcon aria-hidden="true" />
            {:else}
                <PauseIcon aria-hidden="true" />
            {/if}
        </TooltipTrigger>
        <TooltipContent>{label}</TooltipContent>
    </Tooltip>
{/if}
