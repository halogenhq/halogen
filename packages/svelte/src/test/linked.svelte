<script module lang="ts">
    export { linked };
</script>

<script lang="ts">
    import type { Snippet } from 'svelte';
</script>

{#snippet linked(content: Snippet)}<a href="/venues/1">{@render content()}</a>{/snippet}
