<script lang="ts">
    import type { Component } from '@halogenhq/core';
    import type { Snippet } from 'svelte';

    // One of the components that a host's layout holds, by its place.
    let { components, index, child }: { components: Component[]; index: number; child: Snippet<[Component]> } =
        $props();
</script>

{#if index < components.length}{@render child(components[index])}{/if}
