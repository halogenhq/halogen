<script lang="ts">
    import { MenuSub as MenuSubPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof MenuSubPrimitive> = $props();
</script>

<MenuSubPrimitive bind:open {...props} />
