<script lang="ts">
    import { moduleLoading, registeredComponent, registeredElement } from '@halogenhq/core/registry';
    import type { Snippet } from 'svelte';
    import { usePanel } from '@/lib/panel-context.svelte';

    // Its content once the asset module that lists `name` has loaded, as when a partial reload brings a component that
    // the page didn't show, and `fallback` until then.
    let { name, children, fallback }: { name: string; children: Snippet; fallback?: Snippet } = $props();
    const panel = usePanel();
    const loading = $derived(
        registeredElement(name) || registeredComponent(name)
            ? undefined
            : moduleLoading(name, panel.current.assetModules ?? []),
    );
</script>

{#await loading}{@render fallback?.()}{:then}{@render children()}{/await}
