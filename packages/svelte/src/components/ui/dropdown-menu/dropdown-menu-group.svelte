<script lang="ts">
    import { MenuGroup as MenuGroupPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof MenuGroupPrimitive> = $props();
</script>

<MenuGroupPrimitive {...props} />
