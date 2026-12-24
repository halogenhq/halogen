<script lang="ts">
    import { AlertDialog as AlertDialogPrimitive } from '@ui-sdk/svelte/alert-dialog';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof AlertDialogPrimitive> = $props();
</script>

<AlertDialogPrimitive bind:open {...props} />
