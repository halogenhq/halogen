<script lang="ts">
    import { InfiniteScroll } from '@inertiajs/svelte';
    import BellOffIcon from '@lucide/svelte/icons/bell-off';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { SharedTips } from '@/components/patterns/tip';
    import { RunningList } from '@/components/queued-runs';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { SheetHeader, SheetTitle } from '@/components/ui/sheet';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useDatabaseNotifications } from '@/lib/use-database-notifications.svelte';
    import { useIsWriting } from '@/lib/writes';
    import LoadingRows from './loading-rows.svelte';
    import NotificationItem from './notification-item.svelte';
    import QuietButton from './quiet-button.svelte';

    // Filament's `DatabaseNotifications.php`: newest first, a page at a time as the list scrolls.
    let { open, onClose }: { open: boolean; onClose: () => void } = $props();
    const t = useTranslator();
    const stored = useDatabaseNotifications(() => open);
    const panel = usePanel();
    const writing = useIsWriting();
</script>

{#snippet items()}
    {#each stored.notifications ?? [] as item (item.id)}
        <NotificationItem
            stored={item}
            panelPath={panel.current.path}
            onMark={() => stored.mark(item, !item.readAt)}
            onRemove={() => stored.remove(item)}
            onAction={(action, event, run) => stored.open(item, action, event, run)}
            {onClose}
        />
    {/each}
{/snippet}

<SheetHeader class="min-h-13 flex-row flex-wrap items-center gap-x-2 border-b py-1 pe-12">
    <SheetTitle class="me-auto">{t('notifications.heading')}</SheetTitle>
    {#if stored.notifications?.length}
        {#if stored.count > 0}
            <Button variant="link" size="sm" onclick={() => stored.markAllAsRead()}>
                {t('notifications.mark_all_as_read')}
            </Button>
        {/if}
        <DropdownMenu>
            <DropdownMenuTrigger aria-label={t('actions.more')}>
                {#snippet render({ props })}
                    <QuietButton {...props}><EllipsisIcon aria-hidden="true" /></QuietButton>
                {/snippet}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" class="w-auto min-w-40">
                <DropdownMenuGroup>
                    <DropdownMenuItem variant="destructive" onclick={() => stored.clear()}>
                        {t('notifications.clear')}
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    {/if}
</SheetHeader>
<div class="min-h-0 flex-1 overflow-y-auto">
    <RunningList />
    {#if stored.notifications === undefined}
        <LoadingRows rows={3} />
    {:else if stored.notifications.length === 0}
        <EmptyState size="compact" title={t('notifications.empty.heading')} titleAs="p">
            {#snippet icon()}<BellOffIcon />{/snippet}
        </EmptyState>
    {:else}
        <SharedTips>
            {#if open}
                <!-- Pages through `databaseNotifications` alone, leaving the page's address as it is. A closing drawer
                drops it, as the visit that follows may leave the page that the list was loaded on. -->
                <InfiniteScroll data="databaseNotifications" as="ul" preserveUrl onlyNext manual={writing.current}>
                    {#snippet loading()}<LoadingRows rows={1} />{/snippet}
                    {@render items()}
                </InfiniteScroll>
            {:else}
                <ul>
                    {@render items()}
                </ul>
            {/if}
        </SharedTips>
    {/if}
</div>
