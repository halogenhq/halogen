<script lang="ts">
    import { untrack, type Component } from 'svelte';

    let {
        Part,
        commit,
        props: given,
    }: { Part: Component<any>; commit: (props: any) => void; props: Record<string, unknown> } = $props();

    $effect(() => {
        Object.values(given);
        untrack(() => commit(given));
    });
</script>

<Part {...given} />
