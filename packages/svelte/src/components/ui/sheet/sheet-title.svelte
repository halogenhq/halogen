<script lang="ts">
    import { DialogTitle as DialogTitlePrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof DialogTitlePrimitive> = $props();
</script>

<DialogTitlePrimitive class={cn('text-base font-medium text-foreground', className)} {...props} />
