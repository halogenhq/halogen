<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { Dock, PAGE_DOCK } from './context.svelte';

    // Around the header and the page, which share a phone's bar.
    let { children }: { children: Snippet } = $props();
    setContext(PAGE_DOCK, new Dock());
</script>

{@render children()}
