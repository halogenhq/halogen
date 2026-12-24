<script lang="ts">
    import { shownComponents, type CustomLayout } from '@halogenhq/core';
    import { isHidden } from '@halogenhq/core/form-layout';
    import { gridColumns } from '@halogenhq/core/grid';
    import { untrack } from 'svelte';
    import CustomLayoutView from '@/components/layouts/custom-layout.svelte';
    import { cn } from '@/lib/cn';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import GridItems from './grid-items.svelte';
    import type { ItemProps } from './props';

    let { component, context, class: className, style }: ItemProps<CustomLayout> = $props();
    const store = untrack(() => context.store);
    const hidden = useFormSelector(store, () => isHidden(component, store, context.operation));
    // Each component it holds is a slot of its own, in a grid of one column.
    const children = $derived(shownComponents(component.children, context.operation));
    const columns = gridColumns({});
</script>

<div hidden={hidden.current} class={cn('min-w-0', className)} {style}>
    <CustomLayoutView {component} components={children}>
        {#snippet child(component)}<GridItems components={[component]} {columns} {context} />{/snippet}
    </CustomLayoutView>
</div>
