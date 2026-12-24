<script lang="ts">
    import { Dialog as DialogPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof DialogPrimitive> = $props();
</script>

<DialogPrimitive bind:open {...props} />
