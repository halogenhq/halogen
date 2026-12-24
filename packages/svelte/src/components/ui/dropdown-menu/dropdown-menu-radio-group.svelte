<script lang="ts">
    import { MenuRadioGroup as MenuRadioGroupPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';

    let { value = $bindable(), ...props }: ComponentProps<typeof MenuRadioGroupPrimitive> = $props();
</script>

<MenuRadioGroupPrimitive bind:value {...props} />
