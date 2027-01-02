<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Separator } from '@/components/ui/separator';
    import { cn } from '@/lib/cn';

    let { children, class: className, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="field-separator"
    data-content={!!children}
    class={cn('relative -my-2 h-5 text-sm group-data-[variant=outline]/field-group:-mb-2', className)}
    {...props}
>
    <Separator class="absolute inset-0 top-1/2" />
    {#if children}
        <span
            class="relative mx-auto block w-fit bg-background px-2 text-muted-foreground"
            data-slot="field-separator-content"
        >
            {@render children?.()}
        </span>
    {/if}
</div>
