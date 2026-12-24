<script setup lang="ts">
import type { DatabaseNotificationsPosition } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { usePanel } from '@/lib/panel-context';
import NotificationBell from './notification-bell.vue';

// The header and the sidebar's footer both render it, and the one that the panel doesn't place it in renders nothing. A
// count of `null` says that the store failed, which the server reported, and hides the bell until a later page counts
// again.
const { placement } = defineProps<{ placement: DatabaseNotificationsPosition }>();
const panel = usePanel();
const page = usePage();
const count = computed(() => {
    const { unreadDatabaseNotificationsCount = 0 } = page.props;
    return unreadDatabaseNotificationsCount;
});
const settings = computed(() => {
    const { databaseNotifications } = panel.value;
    return (databaseNotifications?.position ?? 'topbar') === placement ? databaseNotifications : undefined;
});
</script>

<template>
    <NotificationBell v-if="settings && count !== null" :settings="settings" :placement="placement" :count="count" />
</template>
