<script lang="ts">
    import type { Node } from './nodes.svelte';
    import Tree from './tree.svelte';

    let { draw }: { draw: () => Node } = $props();
</script>

<Tree of={draw()} />
