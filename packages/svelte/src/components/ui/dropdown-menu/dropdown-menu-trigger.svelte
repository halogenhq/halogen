<script lang="ts">
    import { MenuTrigger as MenuTriggerPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof MenuTriggerPrimitive> = $props();
</script>

<MenuTriggerPrimitive {...props} />
