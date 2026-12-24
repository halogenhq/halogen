<script lang="ts">
    import { CollapsiblePanel as CollapsiblePanelPrimitive } from '@ui-sdk/svelte/collapsible';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof CollapsiblePanelPrimitive> = $props();
</script>

<CollapsiblePanelPrimitive {...props} />
