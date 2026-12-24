<script lang="ts">
    import { SelectGroupLabel as SelectGroupLabelPrimitive } from '@ui-sdk/svelte/select';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof SelectGroupLabelPrimitive> = $props();
</script>

<SelectGroupLabelPrimitive class={cn('px-1.5 py-1 text-xs text-muted-foreground', className)} {...props} />
