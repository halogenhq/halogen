<script lang="ts">
    import type { ComponentProps, Snippet } from 'svelte';
    import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
    import { cn } from '@/lib/cn';

    let {
        title = 'Command Palette',
        description = 'Search for a command to run...',
        children,
        class: className,
        showCloseButton = false,
        open = $bindable(),
        ...props
    }: ComponentProps<typeof Dialog> & {
        title?: string;
        description?: string;
        class?: string;
        showCloseButton?: boolean;
        children: Snippet;
    } = $props();
</script>

<Dialog bind:open {...props}>
    <DialogContent class={cn('top-1/3 translate-y-0 overflow-hidden rounded-xl! p-0', className)} {showCloseButton}>
        <DialogHeader class="sr-only">
            <DialogTitle>
                {title}
            </DialogTitle>
            <DialogDescription>
                {description}
            </DialogDescription>
        </DialogHeader>
        {@render children?.()}
    </DialogContent>
</Dialog>
