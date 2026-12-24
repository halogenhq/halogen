<script lang="ts">
    import { ToolbarButton } from '@ui-sdk/svelte/toolbar';
    import type { Snippet } from 'svelte';
    import { toolClass } from '@/components/fields/tool-button.svelte';
    import { NameTip } from '@/components/patterns/tip';
    import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
    import { cn } from '@/lib/cn';

    // A tool of the toolbar that opens a menu: `trigger` is its icon, and `children` the menu, given the trigger, where
    // the link's popover opens since the menu closes as it does.
    let {
        name,
        active,
        class: className,
        contentClass = 'min-w-48',
        trigger: icon,
        children: content,
    }: {
        name: string;
        active?: boolean;
        class?: string;
        contentClass?: string;
        trigger: Snippet;
        children: Snippet<[opener: () => HTMLElement | null]>;
    } = $props();
    let button: HTMLElement | null = null;
    const opener = () => button;

    function hold(element: HTMLElement) {
        button = element;
        return () => (button = null);
    }

    // A press on a tool would otherwise move the focus away from the editor's selection.
    const onmousedown = (event: MouseEvent) => event.preventDefault();
</script>

<DropdownMenu>
    <NameTip {name} {onmousedown}>
        {#snippet render({ props })}
            <ToolbarButton {...props} {@attach hold} data-active={active || undefined} class={cn(toolClass, className)}>
                {#snippet render({ props })}
                    <DropdownMenuTrigger {...props}>{@render icon()}</DropdownMenuTrigger>
                {/snippet}
            </ToolbarButton>
        {/snippet}
    </NameTip>
    <DropdownMenuContent class={cn('w-auto', contentClass)}>{@render content(opener)}</DropdownMenuContent>
</DropdownMenu>
