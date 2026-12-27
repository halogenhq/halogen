<script lang="ts">
    import { setContext, untrack, type Snippet } from 'svelte';
    import { IN_CARD, type CardAround } from './context';

    let { value = false, children }: { value?: CardAround; children?: Snippet } = $props();
    setContext(
        IN_CARD,
        untrack(() => value),
    );
</script>

{@render children?.()}
