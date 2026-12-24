<script lang="ts">
    import { SelectValue as SelectValuePrimitive } from '@ui-sdk/svelte/select';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof SelectValuePrimitive> = $props();
</script>

<SelectValuePrimitive class={cn('flex flex-1 text-start', className)} {...props} />
