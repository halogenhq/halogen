<script lang="ts">
    import type { Action, ActionItem } from '@halogenhq/core';
    import { dangerOnly, groupKey, headerSlots, type PrimaryChoice } from '@halogenhq/core/action-items';
    import type { Snippet } from 'svelte';
    import { ActionGroupMenu, MenuItems } from '@/components/actions/action-group-menu';
    import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
    import { useFoldsActions, useIsPageHeader } from '@/components/patterns/page-header';
    import { Toolbar } from '@/components/patterns/toolbar';
    import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import type { States } from './slots';

    let {
        items: given,
        states: givenStates,
        running,
        choice,
        label,
        primary: ownPrimary,
        controls,
        onRun,
        class: className,
    }: {
        items: ActionItem[];
        // The bar doesn't show an action without a state.
        states: States;
        running?: string;
        choice: PrimaryChoice;
        // A bar that isn't the page's, as a relation manager's, names itself apart from the page header's.
        label?: string;
        // The page's own primary control, such as a list's New button, in place of an action's.
        primary?: Snippet;
        // The page's own controls, such as its Discussion button, which sit before the primary one and never leave the
        // row.
        controls?: Snippet;
        // A modal that the action opens returns the focus to `trigger`.
        onRun: (action: Action, trigger: HTMLElement | null) => void;
        class?: string;
    } = $props();
    const t = useTranslator();
    const isFolded = useFoldsActions();
    const isPage = useIsPageHeader();
    const size = isPage ? 'lg' : 'md';
    let toolbar = $state.raw<{ more: () => HTMLButtonElement | null | undefined }>();

    const states = $derived.by((): States => {
        if (!isPage) return givenStates;
        return Object.fromEntries(
            Object.entries(givenStates).map(([name, state]) => [name, { ...state, color: undefined }]),
        );
    });
    // A page's header has one filled action, in the panel's primary, and a colour there would read as a state. The
    // declared colours pick the main action before the header leaves them out.
    const slots = $derived.by(() => {
        const { primary, rest, folded, destructive } = headerSlots(
            given,
            (action) => !!givenStates[action.name],
            choice,
        );
        const drawn = <Item extends ActionItem>(item: Item) =>
            isPage ? (dangerOnly(item, givenStates) as Item) : item;
        return {
            primary: primary && drawn(primary),
            rest: rest.map(drawn),
            folded: folded.map(drawn),
            destructive: destructive.map(drawn),
        };
    });
    const items = $derived(slots.rest.map((item) => ({ key: 'group' in item ? groupKey(item) : item.name, item })));
    const hasMenuEnd = $derived(slots.folded.length > 0 || slots.destructive.length > 0);
    const hasPrimary = $derived(!!controls || !!ownPrimary || !!slots.primary);

    const fromMenu = (action: Action) => onRun(action, toolbar?.more() ?? null);
</script>

{#snippet trigger(action: Action, style: Partial<Action>)}
    <ActionTrigger
        action={{ ...action, size: action.size ?? size, ...style }}
        state={states[action.name]}
        view="button"
        running={running === action.name}
        onRun={(element) => onRun(action, element)}
    />
{/snippet}

{#snippet menuEntry(action: Action)}
    <ActionMenuItem
        {action}
        state={states[action.name]}
        running={running === action.name}
        onRun={() => fromMenu(action)}
    />
{/snippet}

{#snippet main()}
    {#if ownPrimary}
        {@render ownPrimary()}
    {:else if slots.primary}
        {@render trigger(slots.primary, { color: slots.primary.color ?? 'primary', outlined: false })}
    {/if}
{/snippet}

{#snippet primary()}
    {#if controls}
        <!-- The toolbar's own gap, so that the page's controls sit as its actions do. -->
        <div class="flex items-center gap-2">{@render controls()}{@render main()}</div>
    {:else}
        {@render main()}
    {/if}
{/snippet}

{#snippet menuEnd()}
    {#each slots.folded as group, index (groupKey(group))}
        {#if index > 0}<DropdownMenuSeparator />{/if}
        <DropdownMenuGroup><MenuItems items={group.group} {states} {running} onRun={fromMenu} /></DropdownMenuGroup>
    {/each}
    {#if slots.folded.length > 0 && slots.destructive.length > 0}<DropdownMenuSeparator />{/if}
    {#each slots.destructive as action (action.name)}{@render menuEntry(action)}{/each}
{/snippet}

{#if items.length > 0 || hasPrimary || hasMenuEnd}
    <Toolbar
        bind:this={toolbar}
        {items}
        label={label ?? t('layout.page_actions')}
        size={isPage ? 'lg' : 'default'}
        isFolded={isFolded.current}
        class={className}
        primary={hasPrimary ? primary : undefined}
        menuEnd={hasMenuEnd ? menuEnd : undefined}
    >
        {#snippet control({ item })}
            {#if 'group' in item}
                <ActionGroupMenu group={{ ...item, size: item.size ?? size }} {states} {running} {onRun} />
            {:else}
                {@render trigger(item, { outlined: !(isPage && item.color === 'danger') || item.outlined })}
            {/if}
        {/snippet}
        {#snippet menuItem({ item })}
            {#if 'group' in item}
                <DropdownMenuGroup>
                    {#if item.label}<DropdownMenuLabel>{item.label}</DropdownMenuLabel>{/if}
                    <MenuItems items={item.group} {states} {running} onRun={fromMenu} />
                </DropdownMenuGroup>
            {:else}
                {@render menuEntry(item)}
            {/if}
        {/snippet}
    </Toolbar>
{/if}
