<script lang="ts">
    import type { GridDirection } from '@halogenhq/core';
    import { choiceLayout, type PerSize } from '@halogenhq/core/grid';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';

    let {
        columns,
        direction,
        class: className,
        children,
        ...props
    }: SvelteHTMLElements['div'] & {
        columns: PerSize<number>;
        direction?: GridDirection | null;
        class?: string;
    } = $props();
    const layout = $derived(choiceLayout(columns, direction));
</script>

<div data-slot="grid-container" class="@container">
    <div data-slot="grid" class={cn(layout.className, className)} style={styleOf(layout.style)} {...props}>
        {@render children?.()}
    </div>
</div>
