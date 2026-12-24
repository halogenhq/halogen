<script lang="ts">
    import { afterWrites } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { SelectTrigger as QuietTrigger } from '@ui-sdk/svelte/select';
    import { Button } from '@/components/patterns/button';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
    import type { WidgetReload } from '@/components/widgets/widget-reload';

    // A chart's filter or a stat's range. The reload waits for a save in flight, whose page would replace what loads before
    // it, and the select shows the pick while it loads.
    let {
        reload,
        queryKey,
        value,
        label,
        items,
        quiet,
    }: {
        label: string;
        reload: WidgetReload;
        queryKey: string;
        value: string;
        items: { value: string; label: string }[];
        // Without a box, beside a label that says what it is of.
        quiet?: boolean;
    } = $props();

    let picked = $state<string | null>(null);

    async function pick(next: string | null) {
        if (!next || next === value) return;
        picked = next;
        await afterWrites();
        router.reload({
            only: [reload.prop],
            data: { [reload.name]: { [queryKey]: next } },
            onFinish: () => (picked = null),
        });
    }
</script>

<Select {items} value={picked ?? value} onValueChange={pick}>
    {#if quiet}
        <QuietTrigger aria-label={label}>
            {#snippet render({ props, state, children })}
                <Button variant="ghost" size="sm" {...props}>{@render children?.(state)}</Button>
            {/snippet}
            <SelectValue />
            <ChevronDownIcon aria-hidden="true" />
        </QuietTrigger>
    {:else}
        <SelectTrigger aria-label={label} size="sm"><SelectValue /></SelectTrigger>
    {/if}
    <SelectContent>
        <SelectGroup>
            {#each items as item (item.value)}
                <SelectItem value={item.value}>{item.label}</SelectItem>
            {/each}
        </SelectGroup>
    </SelectContent>
</Select>
