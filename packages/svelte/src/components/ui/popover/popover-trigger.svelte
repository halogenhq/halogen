<script lang="ts">
    import { PopoverTrigger as PopoverTriggerPrimitive } from '@ui-sdk/svelte/popover';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof PopoverTriggerPrimitive> = $props();
</script>

<PopoverTriggerPrimitive {...props} />
