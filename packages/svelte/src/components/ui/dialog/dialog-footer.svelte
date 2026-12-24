<script lang="ts">
    import { DialogClose } from '@ui-sdk/svelte/dialog';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        showCloseButton = false,
        children,
        ...props
    }: SvelteHTMLElements['div'] & { showCloseButton?: boolean } = $props();
</script>

<div
    data-slot="dialog-footer"
    class={cn(
        '-mx-4 -mb-4 flex flex-col-reverse gap-2 rounded-b-xl border-t bg-muted/50 p-4 sm:flex-row sm:justify-end',
        className,
    )}
    {...props}
>
    {@render children?.()}
    {#if showCloseButton}
        <DialogClose>
            {#snippet render({ props })}
                <Button variant="outline" {...props}>Close</Button>
            {/snippet}
        </DialogClose>
    {/if}
</div>
