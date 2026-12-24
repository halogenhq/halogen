<script lang="ts">
    import type { ActionItem, RecordActionState, Resource } from '@halogenhq/core';
    import { actionsOf } from '@halogenhq/core/action-run';
    import InboxIcon from '@lucide/svelte/icons/inbox';
    import SearchXIcon from '@lucide/svelte/icons/search-x';
    import { ResourceHeaderActions } from '@/components/actions/header-actions';
    import CreateLink from '@/components/create-link.svelte';
    import HostComponent from '@/components/host-component.svelte';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { RenderHook } from '@/components/render-hook';
    import { useTranslator } from '@/lib/i18n';

    let {
        resource,
        tab,
        headerActions,
        narrowed,
        createUrl,
        states,
        onReset,
    }: {
        resource: Resource;
        // A search or a filter narrows the list, so records may exist but not match: it offers Reset instead.
        narrowed: boolean;
        // The label of the tab that holds none, unless it is the one that the list opens on.
        tab: string | undefined;
        createUrl: string | null;
        // The empty state offers those that the table names.
        headerActions: ActionItem[];
        states: Record<string, RecordActionState>;
        onReset: () => void;
    } = $props();

    const t = useTranslator();
    const table = $derived(resource.table);
    const label = $derived(resource.pluralModelLabel);
    const actions = $derived(
        actionsOf(headerActions)
            .filter((action) => table.emptyStateActions?.includes(action.name))
            // The page's header holds the actions' shortcuts.
            .map((action) => ({ ...action, keyBindings: undefined })),
    );
    const heading = $derived(
        tab ? t('table.empty_state.heading_in_tab', { label, tab }) : t('table.empty_state.heading', { label }),
    );
</script>

{#if narrowed}
    <EmptyState
        title={t('table.no_results.heading', { label })}
        titleAs="p"
        description={t('table.no_results.description')}
    >
        {#snippet icon()}
            <SearchXIcon />
        {/snippet}
        {#snippet actions()}
            <Button variant="outline" onclick={onReset}>{t('table.no_results.clear')}</Button>
        {/snippet}
    </EmptyState>
{:else if table.emptyStateComponent}
    <HostComponent name={table.emptyStateComponent.component} props={{ props: table.emptyStateComponent.props }} />
    <RenderHook hook="tableEmptyStateEnd" />
{:else}
    <EmptyState
        title={table.emptyStateHeading ?? heading}
        titleAs="p"
        description={table.emptyStateDescription ?? undefined}
        actions={actions.length > 0 ? tableActions : createUrl ? create : undefined}
    >
        {#snippet icon()}
            {#if table.emptyStateIcon}
                <Icon name={table.emptyStateIcon} />
            {:else}
                <InboxIcon />
            {/if}
        {/snippet}
        {#snippet end()}
            <RenderHook hook="tableEmptyStateEnd" />
        {/snippet}
    </EmptyState>
{/if}

{#snippet tableActions()}
    <ResourceHeaderActions
        class="w-full justify-center"
        {resource}
        {actions}
        {states}
        primary={createUrl ? create : undefined}
    />
{/snippet}

{#snippet create()}
    <Button>
        {#snippet render({ props, state, children })}
            <CreateLink href={createUrl!} {...props}>{@render children?.(state)}</CreateLink>
        {/snippet}
        {t('resources.actions.new', { label: resource.modelLabel })}
    </Button>
{/snippet}
