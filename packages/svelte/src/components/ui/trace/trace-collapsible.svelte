<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Collapsible } from '@/components/ui/collapsible';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        ...props
    }: ComponentProps<typeof Collapsible> &
        (
            | { open?: undefined }
            | {
                  open: boolean;
                  onOpenChange: NonNullable<ComponentProps<typeof Collapsible>['onOpenChange']>;
              }
        ) = $props();
</script>

<Collapsible data-slot="trace-collapsible" class={cn('flex w-full min-w-0 flex-col', className)} {...props} />
