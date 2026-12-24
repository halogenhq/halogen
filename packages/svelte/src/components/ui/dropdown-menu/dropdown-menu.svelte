<script lang="ts">
    import { Menu as MenuPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';

    let { open = $bindable(), ...props }: ComponentProps<typeof MenuPrimitive> = $props();
</script>

<MenuPrimitive bind:open {...props} />
