<script lang="ts">
    import type { SavedView, SavedViewWrite, SavedViews, TableLayout } from '@halogenhq/core';
    import {
        savedViewsUrl,
        viewGroups,
        viewQuery,
        viewUrl,
        writeSavedView,
        type SavedViewNaming,
        type shownView,
    } from '@halogenhq/core/table';
    import BookmarkIcon from '@lucide/svelte/icons/bookmark';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import { Button, type ButtonVariant } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuLabel,
        DropdownMenuRadioGroup,
        DropdownMenuRadioItem,
        DropdownMenuSeparator,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useIsVisiting } from '@/lib/writes';
    import NameDialog from './name-dialog.svelte';

    // A change waits for a write or a visit in flight, which it would interrupt.
    let {
        views,
        shown,
        url,
        base,
        layout,
        variant = 'outline',
        class: className,
        onApply,
        onLayout,
    }: {
        views: SavedViews;
        // The view that the list is in.
        shown: ReturnType<typeof shownView>;
        // The page's URL, whose query a view keeps.
        url: string;
        // The list's address, without its query.
        base: string;
        layout: TableLayout;
        variant?: ButtonVariant;
        class?: string;
        onApply: (url: string) => void;
        onLayout: (layout: TableLayout) => void;
    } = $props();

    const t = useTranslator();
    const visiting = useIsVisiting();
    let naming = $state.raw<SavedViewNaming>();
    let deleting = $state.raw<SavedView>();
    let isDeleting = $state(false);
    const selected = $derived(shown?.view);
    // The layout of a view that opens comes before its records.
    const isEdited = $derived(shown?.isEdited === true && !visiting.current);
    const groups = $derived.by(() => {
        const { mine, shared } = viewGroups(views.views);
        return [
            { name: 'mine', label: t('table.views.mine'), views: mine },
            { name: 'shared', label: t('table.views.shared'), views: shared },
        ].filter((group) => group.views.length > 0);
    });
    const triggerLabel = $derived(
        selected &&
            [t('table.views.trigger', { name: selected.name }), isEdited && t('table.views.edited')]
                .filter(Boolean)
                .join(', '),
    );

    function apply(id: string | null) {
        const view = views.views.find((candidate) => candidate.id === id);
        if (!view) return;
        onApply(viewUrl(base, view.state.query));
        if (view.state.layout) onLayout(view.state.layout);
    }
    const change = (view: SavedView, body: SavedViewWrite) =>
        writeSavedView('patch', savedViewsUrl(base, view.id), body);
    function submit(named: SavedViewNaming, body: SavedViewWrite) {
        if (named.kind === 'rename') return change(named.view, { name: body.name });
        const state =
            named.kind === 'copy'
                ? { query: named.view.state.query, layout: named.view.state.layout }
                : { query: viewQuery(url), layout };
        return writeSavedView('post', savedViewsUrl(base), { ...body, ...state });
    }
    function askDelete(view: SavedView) {
        deleting = view;
        isDeleting = true;
    }
</script>

<DropdownMenu>
    <DropdownMenuTrigger aria-label={triggerLabel}>
        {#snippet render({ props, state, children })}
            <Button class={cn('min-w-0', className)} {variant} {...props}>{@render children?.(state)}</Button>
        {/snippet}
        <BookmarkIcon class={cn(selected && 'fill-current')} aria-hidden="true" />
        <span class="max-w-40 truncate">{selected?.name ?? t('table.views.label')}</span>
        {#if isEdited}
            <span class="text-xs font-normal text-muted-foreground">{t('table.views.edited')}</span>
        {/if}
        <ChevronDownIcon class="ms-auto text-muted-foreground" aria-hidden="true" />
    </DropdownMenuTrigger>
    <DropdownMenuContent class="w-72" align={variant === 'ghost' ? 'end' : 'start'}>
        {#if groups.length === 0}
            <EmptyState size="compact" titleAs="p" title={t('table.views.empty')} />
        {/if}
        {#each groups as group (group.name)}
            <DropdownMenuGroup>
                <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
                <DropdownMenuRadioGroup
                    name={group.name}
                    bind:value={() => (!shown?.isEdited && selected?.id) || '', apply}
                >
                    {#each group.views as view (view.id)}
                        <DropdownMenuRadioItem value={view.id} closeOnSelect>
                            <span class="min-w-0 truncate text-start">{view.name}</span>
                            {#if view.isOwn && (view.isDefault || view.shared)}
                                <span class="ms-auto shrink-0 text-xs text-muted-foreground">
                                    {t(view.isDefault ? 'table.views.default' : 'table.views.shared_badge')}
                                </span>
                            {/if}
                        </DropdownMenuRadioItem>
                    {/each}
                </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
        {/each}
        <DropdownMenuSeparator />
        <DropdownMenuItem disabled={visiting.current} onSelect={() => (naming = { kind: 'save' })}>
            {t('table.views.save')}
        </DropdownMenuItem>
        {#if selected?.isOwn}
            <DropdownMenuItem
                disabled={visiting.current}
                onSelect={() => change(selected, { query: viewQuery(url), layout })}
            >
                <span class="truncate">{t('table.views.update', { name: selected.name })}</span>
            </DropdownMenuItem>
            <DropdownMenuItem
                disabled={visiting.current}
                onSelect={() => (naming = { kind: 'rename', view: selected })}
            >
                {t('table.views.rename')}
            </DropdownMenuItem>
            <DropdownMenuItem
                disabled={visiting.current}
                onSelect={() => change(selected, { isDefault: !selected.isDefault })}
            >
                {t(selected.isDefault ? 'table.views.remove_default' : 'table.views.make_default')}
            </DropdownMenuItem>
            {#if views.canShare || selected.shared}
                <DropdownMenuItem
                    disabled={visiting.current}
                    onSelect={() => change(selected, { shared: !selected.shared })}
                >
                    {t(selected.shared ? 'table.views.unshare' : 'table.views.share')}
                </DropdownMenuItem>
            {/if}
            <DropdownMenuItem variant="destructive" disabled={visiting.current} onSelect={() => askDelete(selected)}>
                {t('table.views.delete')}
            </DropdownMenuItem>
        {/if}
        {#if selected && !selected.isOwn}
            <DropdownMenuItem disabled={visiting.current} onSelect={() => (naming = { kind: 'copy', view: selected })}>
                {t('table.views.copy')}
            </DropdownMenuItem>
        {/if}
    </DropdownMenuContent>
</DropdownMenu>
{#if naming}
    <NameDialog
        {naming}
        canShare={views.canShare}
        submit={(body) => submit(naming!, body)}
        onClosed={() => (naming = undefined)}
    />
{/if}
<ConfirmDialog
    bind:open={isDeleting}
    title={t('table.views.delete_dialog.heading', { name: deleting?.name ?? '' })}
    description={t('table.views.delete_dialog.description')}
    submit={t('table.views.delete_dialog.confirm')}
    danger
    onConfirm={() => void (deleting && writeSavedView('delete', savedViewsUrl(base, deleting.id), {}))}
/>
