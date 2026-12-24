<script lang="ts">
    import { Collapsible as CollapsiblePrimitive } from '@ui-sdk/svelte/collapsible';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof CollapsiblePrimitive> = $props();
</script>

<CollapsiblePrimitive bind:open {...props} />
