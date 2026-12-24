<script lang="ts">
    import { DialogTrigger as DialogTriggerPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof DialogTriggerPrimitive> = $props();
</script>

<DialogTriggerPrimitive {...props} />
