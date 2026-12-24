<script lang="ts">
    import type { Filter } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';

    let {
        filters,
        movesFocus,
        onAdd,
        trigger: button,
    }: {
        filters: Filter[];
        // Whether what adding the filter opens takes the focus, rather than the button.
        movesFocus?: (filter: Filter) => boolean;
        onAdd: (name: string) => void;
        // The button, whose words the menu gives as `children`.
        trigger: Snippet<[{ props: Record<string, unknown>; children: Snippet }]>;
    } = $props();

    const t = useTranslator();
    let element: HTMLElement | null = null;
    function hold(node: HTMLElement) {
        element = node;
        return () => (element = null);
    }

    export function focus() {
        element?.focus();
    }

    // Escape and a click outside add nothing, so they give the focus back to the button.
    let moves = false;
    function add(filter: Filter) {
        moves = movesFocus?.(filter) ?? false;
        onAdd(filter.name);
    }
</script>

{#snippet label()}{t('table.filters.add')}{/snippet}

<DropdownMenu onOpenChange={(open: boolean) => open && (moves = false)}>
    <DropdownMenuTrigger {@attach hold}>
        {#snippet render({ props })}
            {@render button({ props, children: label })}
        {/snippet}
    </DropdownMenuTrigger>
    <DropdownMenuContent align="start" finalFocus={() => (moves ? null : element)}>
        <DropdownMenuGroup>
            {#each filters as filter (filter.name)}
                <DropdownMenuItem onSelect={() => add(filter)}>{filter.label}</DropdownMenuItem>
            {/each}
        </DropdownMenuGroup>
    </DropdownMenuContent>
</DropdownMenu>
