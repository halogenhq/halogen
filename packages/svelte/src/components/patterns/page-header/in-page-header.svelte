<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { IN_PAGE_HEADER } from './context.svelte';

    let { children }: { children: Snippet } = $props();
    setContext(IN_PAGE_HEADER, true);
</script>

{@render children()}
