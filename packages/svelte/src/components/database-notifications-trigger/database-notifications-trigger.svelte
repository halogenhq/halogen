<script lang="ts">
    import type { DatabaseNotificationsPosition } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import { usePanel } from '@/lib/panel-context.svelte';
    import NotificationBell from './notification-bell.svelte';

    // The header and the sidebar's footer both render it, and the one that the panel doesn't place it in renders
    // nothing. A count of `null` says that the store failed, which the server reported, and hides the bell until a later
    // page counts again.
    let { placement }: { placement: DatabaseNotificationsPosition } = $props();
    const panel = usePanel();
    const page = usePage();
    const settings = $derived(panel.current.databaseNotifications);
    const count = $derived(page.props.unreadDatabaseNotificationsCount ?? 0);
</script>

{#if settings && page.props.unreadDatabaseNotificationsCount !== null && (settings.position ?? 'topbar') === placement}
    <NotificationBell {settings} {placement} {count} />
{/if}
