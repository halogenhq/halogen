<script setup lang="ts">
import { InfiniteScroll } from '@inertiajs/vue3';
import { BellOffIcon, EllipsisIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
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
import { useDatabaseNotifications } from '@/lib/use-database-notifications';
import { useIsWriting } from '@/lib/writes';
import LoadingRows from './loading-rows.vue';
import NotificationItem from './notification-item.vue';
import QuietButton from './quiet-button.vue';

// Filament's `DatabaseNotifications.php`: newest first, a page at a time as the list scrolls.
const { open } = defineProps<{ open: boolean }>();
const emit = defineEmits<{ close: [] }>();
const t = useTranslator();
const {
    notifications,
    count,
    mark,
    remove,
    markAllAsRead,
    clear,
    open: openAction,
} = useDatabaseNotifications(() => open);
const writing = useIsWriting();
</script>

<template>
    <SheetHeader class="min-h-13 flex-row flex-wrap items-center gap-x-2 border-b py-1 pe-12">
        <SheetTitle class="me-auto">{{ t('notifications.heading') }}</SheetTitle>
        <template v-if="notifications && notifications.length > 0">
            <Button v-if="count > 0" variant="link" size="sm" @click="markAllAsRead()">
                {{ t('notifications.mark_all_as_read') }}
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger :aria-label="t('actions.more')">
                    <template #render="{ props, children }">
                        <QuietButton v-bind="props"><component :is="children" /></QuietButton>
                    </template>
                    <EllipsisIcon aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" class="w-auto min-w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant="destructive" @click="clear()">
                            {{ t('notifications.clear') }}
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </template>
    </SheetHeader>
    <div class="min-h-0 flex-1 overflow-y-auto">
        <RunningList />
        <LoadingRows v-if="notifications === undefined" :rows="3" />
        <EmptyState
            v-else-if="notifications.length === 0"
            size="compact"
            :title="t('notifications.empty.heading')"
            title-as="p"
        >
            <template #icon><BellOffIcon /></template>
        </EmptyState>
        <SharedTips v-else>
            <!-- Pages through `databaseNotifications` alone, leaving the page's address as it is. A closing drawer drops
                it, as the visit that follows may leave the page that the list was loaded on. -->
            <component
                :is="open ? InfiniteScroll : 'ul'"
                v-bind="
                    open
                        ? {
                              data: 'databaseNotifications',
                              as: 'ul',
                              preserveUrl: true,
                              onlyNext: true,
                              manual: writing,
                          }
                        : {}
                "
            >
                <NotificationItem
                    v-for="stored in notifications"
                    :key="stored.id"
                    :stored="stored"
                    @mark="mark(stored, !stored.readAt)"
                    @remove="remove(stored)"
                    @action="(action, event, run) => openAction(stored, action, event, run)"
                    @close="emit('close')"
                />
                <template v-if="open" #loading><LoadingRows :rows="1" /></template>
            </component>
        </SharedTips>
    </div>
</template>
