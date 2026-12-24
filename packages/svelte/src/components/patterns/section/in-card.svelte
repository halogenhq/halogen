<script lang="ts">
    import { setContext, untrack, type Snippet } from 'svelte';
    import { IN_CARD } from './context';

    let { value = false, children }: { value?: boolean; children?: Snippet } = $props();
    setContext(
        IN_CARD,
        untrack(() => value),
    );
</script>

{@render children?.()}
