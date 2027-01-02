<script module lang="ts">
    export interface ToolbarItem {
        key: string;
    }
</script>

<script lang="ts" generics="Item extends ToolbarItem">
    import { fitActions, fittingCount, primaryWidth, takenWidth } from '@halogenhq/core/fit';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import { untrack, type Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuSeparator,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // A control out of the row stays in it, hidden and inert, so that it is measured again when room comes back.
    let {
        items,
        control,
        menuItem,
        controls,
        primary,
        menuEnd,
        label,
        size = 'default',
        isFolded = false,
        class: className,
    }: {
        items: Item[];
        control?: Snippet<[Item]>;
        // The "More" menu's item that does what the control does, once the row has no room for the control.
        menuItem?: Snippet<[Item]>;
        // Stands before the "More" button and never leaves the row, as a page's own Discussion button.
        controls?: Snippet;
        // Ends the row after the "More" button and never leaves it, as a page's primary action.
        primary?: Snippet;
        // The "More" menu always ends with these, apart from the rest, as a page's destructive actions.
        menuEnd?: Snippet;
        label?: string;
        // The "More" button's: a small ghost one where the row's controls are, as in the selection bar, and a page's own.
        size?: 'sm' | 'default' | 'lg';
        // Keeps several items in the "More" menu, whatever the row's room. A lone one stands by itself while it fits.
        isFolded?: boolean;
        class?: string;
    } = $props();
    const t = useTranslator();
    let row = $state<HTMLElement>();
    let fitting = $state(untrack(() => items.length));
    const alwaysMore = $derived(!!menuEnd);
    const shown = $derived(isFolded && (items.length > 1 || alwaysMore) ? 0 : fitting);
    const overflow = $derived(items.slice(shown));
    const hasControls = $derived(!!controls);
    const hasPrimary = $derived(!!primary);
    // Callers build the items as they render. Another set of controls is measured at once, and the observer sees a
    // control that changes its width.
    const keys = $derived(items.map((item) => item.key).join('\n'));

    $effect(() => {
        void keys;
        const element = row!;
        const cell = element.parentElement?.matches('[data-slot="page-actions"]') ? element.parentElement : null;
        const measure = () => {
            const width = (selector: string) =>
                element.querySelector<HTMLElement>(`:scope > ${selector}`)?.getBoundingClientRect().width ?? 0;
            const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
            const widths = [...element.querySelectorAll<HTMLElement>(':scope > [data-toolbar-item]')].map(
                (item) => item.getBoundingClientRect().width,
            );
            const more = width('[data-toolbar-more]');
            const kept =
                (hasControls ? width('[data-toolbar-controls]') + gap : 0) +
                (hasPrimary ? primaryWidth(element) + gap : 0);
            const fixed = kept + (alwaysMore ? more + gap : 0);
            fitting = fittingCount(widths, element.clientWidth - fixed, gap, alwaysMore ? 0 : more);
            if (cell) {
                fitActions(cell, element, (room) => takenWidth(widths, room - kept, gap, more, alwaysMore) + kept);
            }
        };
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        for (const child of element.children) observer.observe(child);
        if (cell) observer.observe(cell.parentElement!);
        measure();
        return () => observer.disconnect();
    });

    // An action run from the menu returns the focus to the "More" button.
    export function more() {
        return row?.querySelector<HTMLButtonElement>(':scope > [data-toolbar-more] > button');
    }
</script>

<div bind:this={row} role="group" aria-label={label} class={cn('relative flex min-w-0 items-center gap-2', className)}>
    {#each items as item, index (item.key)}
        <div
            data-toolbar-item=""
            data-overflow={index >= shown ? '' : undefined}
            inert={index >= shown}
            class="flex shrink-0 data-overflow:pointer-events-none data-overflow:invisible data-overflow:absolute"
        >
            {@render control?.(item)}
        </div>
    {/each}
    {#if controls}
        <div data-toolbar-controls="" class="flex flex-none items-center gap-2">{@render controls()}</div>
    {/if}
    <div
        data-toolbar-more=""
        data-overflow={overflow.length > 0 || alwaysMore ? undefined : ''}
        inert={overflow.length === 0 && !alwaysMore}
        class="data-overflow:pointer-events-none data-overflow:invisible data-overflow:absolute"
    >
        <DropdownMenu>
            <DropdownMenuTrigger aria-label={t('actions.more')}>
                {#snippet render({ props })}
                    <Button
                        variant={size === 'sm' ? 'ghost' : 'outline'}
                        size={size === 'default' ? 'icon' : `icon-${size}`}
                        {...props}
                    >
                        <EllipsisIcon aria-hidden="true" />
                    </Button>
                {/snippet}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" class="w-max!">
                {#if overflow.length > 0}
                    <DropdownMenuGroup>
                        {#each overflow as item (item.key)}{@render menuItem?.(item)}{/each}
                    </DropdownMenuGroup>
                {/if}
                {#if menuEnd && overflow.length > 0}<DropdownMenuSeparator />{/if}
                {@render menuEnd?.()}
            </DropdownMenuContent>
        </DropdownMenu>
    </div>
    {#if primary}
        <div data-toolbar-primary="" class="flex max-w-(--primary-width) flex-none *:max-w-full">
            {@render primary()}
        </div>
    {/if}
</div>
