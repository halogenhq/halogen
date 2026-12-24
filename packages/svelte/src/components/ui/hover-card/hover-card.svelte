<script lang="ts">
    import { HoverCard as HoverCardPrimitive } from '@ui-sdk/svelte/hover-card';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof HoverCardPrimitive> = $props();
</script>

<HoverCardPrimitive bind:open {...props} />
