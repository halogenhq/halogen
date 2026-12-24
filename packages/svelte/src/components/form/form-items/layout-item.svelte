<script lang="ts">
    import { isRelated, type LayoutComponent } from '@halogenhq/core';
    import { isHidden } from '@halogenhq/core/form-layout';
    import { untrack } from 'svelte';
    import { cn } from '@/lib/cn';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import FormLayout from './form-layout.svelte';
    import type { ItemProps } from './props';
    import RelatedRecord from './related-record.svelte';

    // A layout or a content component that its conditions hide stays mounted, as its fields, which carry the conditions
    // too.
    let { component, context, class: className, style }: ItemProps<LayoutComponent> = $props();
    const store = untrack(() => context.store);
    const hidden = useFormSelector(store, () => isHidden(component, store, context.operation));
    const inner = $derived(
        'inlineLabel' in component && component.inlineLabel ? { ...context, inlineLabel: true } : context,
    );
</script>

<div hidden={hidden.current} class={cn('min-w-0', className)} {style}>
    {#if isRelated(component)}
        <RelatedRecord {component} context={inner} />
    {:else}
        <FormLayout {component} context={inner} />
    {/if}
</div>
