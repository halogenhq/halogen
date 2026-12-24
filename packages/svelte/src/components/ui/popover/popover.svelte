<script lang="ts">
    import { Popover as PopoverPrimitive } from '@ui-sdk/svelte/popover';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof PopoverPrimitive> = $props();
</script>

<PopoverPrimitive bind:open {...props} />
