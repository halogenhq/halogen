<script lang="ts">
    import { registeredElement } from '@halogenhq/core/registry';
    import type { Snippet } from 'svelte';
    import AfterModuleOf from '@/components/after-module-of.svelte';
    import HostBoundary from '@/components/host-boundary.svelte';
    import HostElement from '@/components/host-element.svelte';
    import UnknownComponent from '@/components/unknown-component.svelte';
    import { hostComponent } from '@/lib/registry';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    // A component (`registerHalogenComponent`) or a custom element (`registerHalogenElement`), or a notice when no asset
    // module registers it, its code fails to load or it throws. The server runs no asset module, so the browser draws
    // all of them, and the server's page holds `fallback` in their place, which shows too until the code has loaded.
    let {
        name,
        props,
        fallback,
    }: {
        // The name that the host's asset module registers the component under.
        name: string;
        props: object;
        fallback?: Snippet;
    } = $props();

    const hydrated = useIsHydrated();
</script>

{#if !hydrated.current}
    {@render fallback?.()}
{:else}
    <HostBoundary {name}>
        <AfterModuleOf {name} {fallback}>
            {const entry = $derived(hostComponent(name))}
            {#if registeredElement(name)}
                <HostElement {name} {props} {fallback} />
            {:else if entry}
                {#await entry.loaded === undefined && entry.loading}
                    {@render fallback?.()}
                {:then}
                    {const Loaded = $derived(entry.loaded)}
                    {#if Loaded}<Loaded {...props} />{:else}<UnknownComponent {name} isBroken />{/if}
                {/await}
            {:else}
                <UnknownComponent {name} />
            {/if}
        </AfterModuleOf>
    </HostBoundary>
{/if}
