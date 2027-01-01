<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const sidebarMenuButtonVariants = cva(
        'peer/menu-button group/menu-button flex w-full items-center gap-2 overflow-hidden rounded-md p-2 text-start text-sm ring-sidebar-ring outline-hidden transition-[width,height,padding] group-has-data-[sidebar=menu-action]/menu-item:pe-8 group-data-[collapsible=icon]:size-8! group-data-[collapsible=icon]:p-2! hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 active:bg-sidebar-accent active:text-sidebar-accent-foreground disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 data-open:hover:bg-sidebar-accent data-open:hover:text-sidebar-accent-foreground data-active:bg-sidebar-accent data-active:font-medium data-active:text-sidebar-accent-foreground [&_svg]:size-4 [&_svg]:shrink-0 [&>span:last-child]:truncate',
        {
            variants: {
                variant: {
                    default: 'hover:bg-sidebar-accent hover:text-sidebar-accent-foreground',
                    outline:
                        'bg-background shadow-[0_0_0_1px_var(--sidebar-border)] hover:bg-sidebar-accent hover:text-sidebar-accent-foreground hover:shadow-[0_0_0_1px_var(--sidebar-accent)]',
                },
                size: {
                    default: 'h-8 text-sm',
                    sm: 'h-7 text-xs',
                    lg: 'h-12 text-sm group-data-[collapsible=icon]:p-0!',
                },
            },
            defaultVariants: {
                variant: 'default',
                size: 'default',
            },
        },
    );

    export type SidebarMenuButtonVariants = VariantProps<typeof sidebarMenuButtonVariants>;
</script>

<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';
    import { useSidebar } from './context';

    type Placement = Pick<ComponentProps<typeof TooltipContent>, 'side' | 'align'>;

    let {
        render: custom,
        isActive = false,
        variant = 'default',
        size = 'default',
        tooltip,
        class: className,
        children,
        ...props
    }: SvelteHTMLElements['button'] &
        SidebarMenuButtonVariants & {
            render?: Render;
            isActive?: boolean;
            tooltip?: string | (Placement & { text: string });
        } = $props();

    const sidebar = useSidebar();
    let tooltipOpen = $state(false);
    const tooltipDisabled = $derived(sidebar.state !== 'collapsed' || sidebar.isMobile);

    // A disabled tooltip stays open, so close it when the sidebar expands.
    $effect(() => {
        if (tooltipDisabled) {
            tooltipOpen = false;
        }
    });

    const bound = $derived({
        'data-slot': 'sidebar-menu-button',
        'data-sidebar': 'menu-button',
        'data-size': size,
        'data-active': isActive ? '' : undefined,
        ...props,
        class: cn(sidebarMenuButtonVariants({ variant, size }), className),
    });
    const hint = $derived(typeof tooltip === 'string' ? { text: tooltip } : tooltip);
</script>

{#if hint}
    {const { text, ...placement } = $derived(hint)}
    <Tooltip disabled={tooltipDisabled} bind:open={tooltipOpen}>
        {#if custom}
            <TooltipTrigger {...bound}>
                {#snippet render({ props })}{@render custom?.({ props, children })}{/snippet}
            </TooltipTrigger>
        {:else}
            <TooltipTrigger {...bound} {children} />
        {/if}
        <TooltipContent side="right" align="center" {...placement}>{text}</TooltipContent>
    </Tooltip>
{:else if custom}
    {@render custom({ props: bound, children })}
{:else}
    <button {...bound}>{@render children?.()}</button>
{/if}
