<script lang="ts">
    import { DialogClose as DialogClosePrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof DialogClosePrimitive> = $props();
</script>

<DialogClosePrimitive {...props} />
