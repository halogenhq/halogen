<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The drawer's code, which the bell starts as the pointer presses it or the focus reaches it, and the drawer waits
    // for.
    const load = () => import('@/components/database-notifications/database-notifications.svelte');
    const DatabaseNotifications = lazyPart(load, 'DatabaseNotifications');
    const starts = { onpointerdown: () => void load(), onfocus: () => void load() };
</script>

<script lang="ts">
    import {
        subscribeToDatabaseNotificationsOpen,
        type DatabaseNotificationsPosition,
        type DatabaseNotifications as Settings,
    } from '@halogenhq/core';
    import BellIcon from '@lucide/svelte/icons/bell';
    import { announce } from '@ui-sdk/core';
    import { untrack } from 'svelte';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import { Button } from '@/components/patterns/button';
    import SheetContent from '@/components/patterns/sheet.svelte';
    import { NameTip } from '@/components/patterns/tip';
    import Suspense from '@/components/suspense.svelte';
    import { Badge } from '@/components/ui/badge';
    import { Sheet, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
    import { SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import { usePolling } from '@/lib/use-polling.svelte';

    // `openDatabaseNotifications()` from a host's component opens the drawer too.
    let {
        settings,
        placement,
        count,
    }: { settings: Settings; placement: DatabaseNotificationsPosition; count: number } = $props();
    const t = useTranslator();
    let open = $state(false);
    $effect(() => subscribeToDatabaseNotificationsOpen(() => (open = true)));

    // Every page carries the count, and the bell reloads it alone. UI SDK's live region reads out a rise that a poll
    // finds.
    usePolling(
        untrack(() => settings.pollingInterval ?? 0),
        () => {
            const before = count;
            return {
                only: ['unreadDatabaseNotificationsCount'],
                onSuccess: (page) => {
                    const after = page.props.unreadDatabaseNotificationsCount ?? 0;
                    if (after > before) announce(t('notifications.unread', { count: after }));
                },
            };
        },
        () => !!settings.pollingInterval,
    );

    const heading = $derived(t('notifications.heading'));
    const label = $derived(count > 0 ? t('notifications.open', { count }) : heading);
    const shown = $derived(count > 99 ? '99+' : count);
</script>

{#snippet icon()}<AliasedIcon alias="topbarOpenDatabaseNotificationsButton" fallback={BellIcon} />{/snippet}

<Sheet bind:open>
    {#if placement === 'sidebar'}
        <SidebarMenu>
            <SidebarMenuItem>
                <SheetTrigger>
                    {#snippet render({ props })}
                        <SidebarMenuButton aria-label={label} {...starts} {...props}>
                            {@render icon()}
                            <span>{heading}</span>
                        </SidebarMenuButton>
                    {/snippet}
                </SheetTrigger>
                {#if count > 0}<SidebarMenuBadge class="tabular-nums">{shown}</SidebarMenuBadge>{/if}
            </SidebarMenuItem>
        </SidebarMenu>
    {:else}
        <NameTip name={label} container={body}>
            {#snippet render({ props: tip })}
                <SheetTrigger {...tip}>
                    {#snippet render({ props })}
                        <Button variant="ghost" size="icon-sm" {...starts} {...props} class="relative">
                            {@render icon()}
                            {#if count > 0}
                                <Badge
                                    aria-hidden="true"
                                    class="pointer-events-none absolute -end-1.5 -top-1.5 h-4 min-w-4 px-1 tabular-nums"
                                >
                                    {shown}
                                </Badge>
                            {/if}
                        </Button>
                    {/snippet}
                </SheetTrigger>
            {/snippet}
        </NameTip>
    {/if}
    <!-- The whole width of a phone, where the drawer is the page, and a sheet from `sm`. -->
    <SheetContent
        class="gap-0 data-[side=left]:w-full data-[side=left]:sm:max-w-105 data-[side=right]:w-full data-[side=right]:sm:max-w-105"
    >
        <Suspense>
            {#snippet fallback()}
                <SheetHeader class="border-b pe-12"><SheetTitle>{heading}</SheetTitle></SheetHeader>
            {/snippet}
            <DatabaseNotifications {open} onClose={() => (open = false)} />
        </Suspense>
    </SheetContent>
</Sheet>
