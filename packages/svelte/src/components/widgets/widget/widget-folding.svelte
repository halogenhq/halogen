<script lang="ts">
    import { widgetNames, type Widget } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { useFold } from './use-fold.svelte';

    let { widgets, children }: { widgets: Widget[]; children: Snippet } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const fold = useFold();
    const shown = $derived(fold.shown);
    const id = $props.id();
    const page = usePage();
    const names = $derived(widgetNames(widgets, page.props));
    const label = $derived.by(() => {
        if (names.length === 0) return t(shown ? 'widgets.hide_unnamed' : 'widgets.show_unnamed');
        const named = { headings: new Intl.ListFormat(locale.current).format(names) };
        return t(shown ? 'widgets.hide' : 'widgets.show', named);
    });
</script>

<div class="flex flex-col gap-2">
    <Button
        class="-ms-2.75 max-w-full self-start text-muted-foreground max-sm:-my-2"
        variant="ghost"
        aria-expanded={shown}
        aria-controls={shown ? id : undefined}
        onclick={fold.toggle}
    >
        <ChevronDownIcon class={shown ? 'rotate-180' : undefined} aria-hidden="true" />
        <span class="truncate">{label}</span>
    </Button>
    {#if shown}
        <div {id}>{@render children()}</div>
    {/if}
</div>
