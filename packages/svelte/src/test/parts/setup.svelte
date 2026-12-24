<script lang="ts">
    import { untrack } from 'svelte';
    import type { Drawn } from '.';
    import Nodes from './nodes.svelte';

    let { setup, props }: { setup: (props: object) => () => Drawn; props: object } = $props();
    const draw = untrack(() => setup(props));
</script>

<Nodes of={draw()} />
