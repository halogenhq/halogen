<script lang="ts">
    import { Tooltip } from 'layerchart';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof Tooltip.Root> = $props();
</script>

<Tooltip.Root variant="none" {...props} />
