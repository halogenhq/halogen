<script lang="ts">
    import { layoutSlot, type Component, type CustomLayout, type CustomLayoutProps } from '@halogenhq/core';
    import { registeredElement } from '@halogenhq/core/registry';
    import type { Component as SvelteComponent, Snippet } from 'svelte';
    import AfterModuleOf from '@/components/after-module-of.svelte';
    import HostBoundary from '@/components/host-boundary.svelte';
    import HostComponent from '@/components/host-component.svelte';
    import HostElement from '@/components/host-element.svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';
    import LayoutSlot from './layout-slot.svelte';

    // A host's layout, whose asset module registers its component. `child` draws each of its `components`, which a
    // component gets as the components of its `slots`, and a custom element in its light DOM under the slots that its
    // `slotNames` names.
    let {
        component,
        components,
        child,
    }: { component: CustomLayout; components: Component[]; child: Snippet<[Component]> } = $props();
    const hydrated = useIsHydrated();
    const names = $derived(components.map((_, index) => layoutSlot(index)));

    // One for each place, so that a change of the components keeps what a child holds.
    const slots: SvelteComponent[] = [];
    const slotAt = (index: number) =>
        (slots[index] ??= ((internals: any) =>
            (LayoutSlot as SvelteComponent<any>)(internals, {
                index,
                get components() {
                    return components;
                },
                get child() {
                    return child;
                },
            })) as SvelteComponent);
    const given = $derived<CustomLayoutProps<unknown, SvelteComponent>>({
        component,
        props: component.props,
        slots: names.map((_, index) => slotAt(index)),
    });
</script>

{#if hydrated.current && registeredElement(component.component)}
    <HostBoundary name={component.component}>
        <AfterModuleOf name={component.component}>
            <HostElement name={component.component} props={{ component, props: component.props, slotNames: names }}>
                {#each names as name, index (name)}
                    <div {...{ slot: name }} class="min-w-0">{@render child(components[index])}</div>
                {/each}
            </HostElement>
        </AfterModuleOf>
    </HostBoundary>
{:else}
    <HostComponent name={component.component} props={given} />
{/if}
