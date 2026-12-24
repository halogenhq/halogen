<script lang="ts">
    import { Tooltip as TooltipPrimitive } from '@ui-sdk/svelte/tooltip';
    import type { ComponentProps } from 'svelte';

    let { delay = 0, open = $bindable(), ...props }: ComponentProps<typeof TooltipPrimitive> = $props();
</script>

<TooltipPrimitive {delay} bind:open {...props} />
