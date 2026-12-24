<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Separator } from '@/components/ui/separator';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof Separator> = $props();
</script>

<Separator data-slot="item-separator" orientation="horizontal" class={cn('my-2', className)} {...props} />
