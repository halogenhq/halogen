<script lang="ts">
    import { TooltipTrigger as TooltipTriggerPrimitive } from '@ui-sdk/svelte/tooltip';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof TooltipTriggerPrimitive> = $props();
</script>

<TooltipTriggerPrimitive {...props} />
