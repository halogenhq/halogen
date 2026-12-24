<script lang="ts">
    import { HoverCardTrigger as HoverCardTriggerPrimitive } from '@ui-sdk/svelte/hover-card';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof HoverCardTriggerPrimitive> = $props();
</script>

<HoverCardTriggerPrimitive {...props} />
