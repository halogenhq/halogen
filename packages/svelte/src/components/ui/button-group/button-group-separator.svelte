<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Separator } from '@/components/ui/separator';
    import { cn } from '@/lib/cn';

    let { class: className, orientation = 'vertical', ...props }: ComponentProps<typeof Separator> = $props();
</script>

<Separator
    data-slot="button-group-separator"
    {orientation}
    class={cn(
        'relative self-stretch bg-input data-horizontal:mx-px data-horizontal:w-auto data-vertical:my-px data-vertical:h-auto',
        className,
    )}
    {...props}
/>
