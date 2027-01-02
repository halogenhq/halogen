<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { getContext } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { SheetClose, SheetDescription, SheetTitle } from '@/components/ui/sheet';
    import { useTranslator } from '@/lib/i18n';
    import { SIDE_PANEL, type Place } from './context.svelte';

    // The panel's header, over the place that its owner draws in.
    let { titleId, isDialog = false }: { titleId: string; isDialog?: boolean } = $props();
    const t = useTranslator();
    const place = getContext<Place>(SIDE_PANEL);

    // The panel that takes this one's place, as it docks, may have mounted first.
    function hold(part: 'panel' | 'tools' | 'target', element: HTMLElement | null) {
        place[part] = element;
        return () => {
            if (place[part] === element) place[part] = null;
        };
    }
    const holdHeader = (header: HTMLElement) =>
        hold('panel', header.closest<HTMLElement>('section, [data-halogen-sheet]'));
    const holdTools = (tools: HTMLElement) => hold('tools', tools);
    const holdTarget = (target: HTMLElement) => hold('target', target);

    const heading = $derived({
        id: titleId,
        tabindex: -1,
        'data-side-panel-title': '',
        class: 'text-base font-medium text-foreground outline-none',
    });
</script>

{#if place.opened}
    {const { title, description } = $derived(place.opened)}
    <div {@attach holdHeader} class="flex min-h-14 items-center gap-2 border-b py-2 ps-4 pe-3">
        <div class="min-w-0 flex-1">
            {#if isDialog}<SheetTitle {...heading}>{title}</SheetTitle>{:else}<h2 {...heading}>{title}</h2>{/if}
            {#if description && isDialog}
                <SheetDescription class="text-sm text-muted-foreground">{description}</SheetDescription>
            {:else if description}
                <p class="text-sm text-muted-foreground">{description}</p>
            {/if}
        </div>
        <div {@attach holdTools} class="flex items-center gap-1 empty:hidden"></div>
        {#if isDialog}
            <SheetClose aria-label={t('layout.close')}>
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-sm" {...props}><XIcon aria-hidden="true" /></Button>
                {/snippet}
            </SheetClose>
        {:else}
            <Button variant="ghost" size="icon-sm" aria-label={t('layout.close')} onclick={() => (place.opened = null)}>
                <XIcon aria-hidden="true" />
            </Button>
        {/if}
    </div>
    <div {@attach holdTarget} class="flex min-h-0 flex-1 flex-col"></div>
{/if}
