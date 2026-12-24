<script lang="ts" generics="Given">
    import type { Snippet } from 'svelte';

    let { snippet, given }: { snippet: Snippet<[Given]>; given: Given } = $props();
</script>

{@render snippet(given)}
