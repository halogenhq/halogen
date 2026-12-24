<script lang="ts">
    import type { Node } from './nodes.svelte';
    import Tree from './tree.svelte';

    let { setup, props }: { setup: (props: any) => () => Node; props: object } = $props();
    // svelte-ignore state_referenced_locally
    const draw = setup(props);
</script>

<Tree of={draw()} />
