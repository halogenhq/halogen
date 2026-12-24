<script lang="ts">
    import { getContext } from 'svelte';
    import { POPUP_CONTAINER, type PopupContainer } from '@/components/actions/action-trigger';
    import { Tip } from '@/components/patterns/tip';
    import { DropdownMenu } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { SHARED_MENUS, type ActionGroupMenuProps, type SharedMenuOf } from './context';
    import GroupTrigger from './group-trigger.svelte';
    import MenuContent from './menu-content.svelte';
    import MenuItems from './menu-items.svelte';

    let {
        group,
        states,
        running,
        bulk = false,
        joined = false,
        inline = false,
        row,
        title,
        onRun,
    }: ActionGroupMenuProps = $props();
    const t = useTranslator();
    const menuOf = getContext<SharedMenuOf | undefined>(SHARED_MENUS);
    const container = getContext<PopupContainer | undefined>(POPUP_CONTAINER);
    const shared = $derived(menuOf?.(group));

    // Filled as the trigger mounts, so that a menu that rows share reads it as it opens.
    const trigger: { current: HTMLElement | null } = { current: null };
    function hold(element: HTMLElement) {
        trigger.current = element;
        return () => (trigger.current = null);
    }

    const view = $derived(group.view ?? (bulk ? 'button' : 'iconButton'));
    const label = $derived.by(() => {
        if (group.label) return group.label;
        if (bulk) return t('table.actions.open_bulk');
        return title ? t('table.actions.open_for', { title }) : t('table.actions.open');
    });
    // An icon button shows the group's own label or tooltip as its tooltip; the default "Open actions" needs none.
    const tooltip = $derived(group.tooltip ?? (view === 'iconButton' ? group.label : undefined));
    const opener = $derived({
        group,
        view,
        label,
        joined,
        inline,
        controller: shared,
        payload: row === undefined ? undefined : { row, trigger },
    });
</script>

{#snippet drawnTrigger()}
    {#if tooltip}
        <Tip text={tooltip} container={container?.()}>
            {#snippet render({ props })}<GroupTrigger {...props} {...opener} {@attach hold} />{/snippet}
        </Tip>
    {:else}
        <GroupTrigger {...opener} {@attach hold} />
    {/if}
{/snippet}

{#if shared}
    {@render drawnTrigger()}
{:else}
    <DropdownMenu>
        {@render drawnTrigger()}
        <MenuContent {group} container={container?.()}>
            <MenuItems
                items={group.group}
                {states}
                {running}
                {bulk}
                onRun={(action) => onRun(action, trigger.current)}
            />
        </MenuContent>
    </DropdownMenu>
{/if}
