<script lang="ts">
    import { AlertDialogTrigger as AlertDialogTriggerPrimitive } from '@ui-sdk/svelte/alert-dialog';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof AlertDialogTriggerPrimitive> = $props();
</script>

<AlertDialogTriggerPrimitive {...props} />
