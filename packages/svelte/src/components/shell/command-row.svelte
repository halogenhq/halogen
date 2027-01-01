<script lang="ts">
    import { isBrowserClick } from '@halogenhq/core';
    import type { ComponentProps } from 'svelte';
    import { CommandItem } from '@/components/ui/command';
    import { cn } from '@/lib/cn';

    // `href` is where the command leads, which makes it a link that the browser can open in a tab.
    type Item = ComponentProps<typeof CommandItem>;
    let { class: className, href, onSelect, ...props }: Item & { href?: string } = $props();

    // The registry keeps the room of its check on every row, which would hold the details off the row's end.
    const classes =
        'min-h-9 gap-3 px-3 pointer-coarse:min-h-11 [&>svg:first-child]:text-muted-foreground not-data-[checked=true]:[&>svg:last-child]:hidden';

    const select: typeof onSelect = (event, details) => {
        if (href !== undefined && isBrowserClick(event)) return;
        event.preventDefault();
        return onSelect?.(event, details);
    };
</script>

{#snippet link({ props: attributes, state, children }: Parameters<NonNullable<Item['render']>>[0])}
    <a {...attributes} {href} tabindex="-1">{@render children?.(state)}</a>
{/snippet}

<CommandItem
    class={cn(classes, className)}
    render={href === undefined ? undefined : link}
    onSelect={select}
    {...props}
/>
