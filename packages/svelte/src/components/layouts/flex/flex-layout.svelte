<script lang="ts">
    import type { Flex } from '@halogenhq/core';
    import { flexRow } from '@halogenhq/core/form-layout';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    // A row once its own container is as wide as its `from` size, or always without one, so that a main column and an
    // aside sit side by side only where the region holds both.
    let {
        component,
        class: className,
        children,
        ...props
    }: SvelteHTMLElements['div'] & { component: Flex; class?: string } = $props();
</script>

<div data-slot="flex-container" class="@container">
    <div
        data-slot="flex"
        class={cn('flex flex-col gap-5 max-sm:has-data-halogen-card:gap-3', flexRow(component), className)}
        {...props}
    >
        {@render children?.()}
    </div>
</div>
