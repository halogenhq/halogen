<script lang="ts">
    import { CollapsibleTrigger as CollapsibleTriggerPrimitive } from '@ui-sdk/svelte/collapsible';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof CollapsibleTriggerPrimitive> = $props();
</script>

<CollapsibleTriggerPrimitive {...props} />
