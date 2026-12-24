<script lang="ts">
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import { MessageScroller as MessageScrollerPrimitive } from '@shadcn-svelte/primitives/message-scroller';
    import type { ComponentProps } from 'svelte';
    import { Button, type ButtonVariants } from '@/components/ui/button';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        direction = 'end',
        class: className,
        children,
        render,
        variant = 'secondary',
        size = 'icon-sm',
        ...props
    }: ComponentProps<typeof MessageScrollerPrimitive.Button> & ButtonVariants & { render?: Render } = $props();
</script>

{#snippet content()}
    {#if children}
        {@render children()}
    {:else}
        <ArrowDownIcon />
        <span class="sr-only">{direction === 'end' ? 'Scroll to end' : 'Scroll to start'}</span>
    {/if}
{/snippet}

<MessageScrollerPrimitive.Button
    data-slot="message-scroller-button"
    data-direction={direction}
    data-variant={variant}
    data-size={size}
    {direction}
    class={cn(
        'absolute inset-s-1/2 -translate-x-1/2 rtl:translate-x-1/2 border-border bg-background text-foreground transition-[translate,scale,opacity] duration-200 hover:bg-muted hover:text-foreground data-[active=false]:pointer-events-none data-[active=false]:scale-95 data-[active=false]:opacity-0 data-[active=false]:duration-400 data-[active=false]:ease-[cubic-bezier(0.7,0,0.84,0)] data-[active=true]:translate-y-0 data-[active=true]:scale-100 data-[active=true]:opacity-100 data-[active=true]:ease-[cubic-bezier(0.23,1,0.32,1)] data-[direction=end]:bottom-4 data-[direction=end]:data-[active=false]:translate-y-full data-[direction=start]:top-4 data-[direction=start]:data-[active=false]:-translate-y-full rtl:translate-x-1/2 data-[direction=start]:[&_svg]:rotate-180',
        className,
    )}
    {...props}
>
    {#snippet child({ props })}
        {#if render}
            {@render render({ props, children: content })}
        {:else}
            <Button {variant} {size} {...props}>{@render content()}</Button>
        {/if}
    {/snippet}
</MessageScrollerPrimitive.Button>
