<script lang="ts">
    import { SelectGroup as SelectGroupPrimitive } from '@ui-sdk/svelte/select';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof SelectGroupPrimitive> = $props();
</script>

<SelectGroupPrimitive class={cn('scroll-my-1 p-1', className)} {...props} />
