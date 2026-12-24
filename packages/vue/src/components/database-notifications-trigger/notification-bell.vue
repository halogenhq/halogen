<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The drawer's code, which the bell starts as the pointer presses it or the focus reaches it, and the drawer waits for.
const load = () => import('@/components/database-notifications/database-notifications.vue');
const DatabaseNotifications = lazyPart(load);
</script>

<script setup lang="ts">
import {
    subscribeToDatabaseNotificationsOpen,
    type DatabaseNotifications as Settings,
    type DatabaseNotificationsPosition,
} from '@halogenhq/core';
import { BellIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import { Button } from '@/components/patterns/button';
import SheetContent from '@/components/patterns/sheet.vue';
import { NameTip } from '@/components/patterns/tip';
import PartSuspense from '@/components/suspense.vue';
import { Badge } from '@/components/ui/badge';
import { Sheet, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { usePolling } from '@/lib/use-polling';

// `openDatabaseNotifications()` from a host's component opens the drawer too.
const { settings, placement, count } = defineProps<{
    settings: Settings;
    placement: DatabaseNotificationsPosition;
    count: number;
}>();
const t = useTranslator();
const open = ref(false);
const label = computed(() => (count > 0 ? t('notifications.open', { count }) : t('notifications.heading')));
const shown = computed(() => (count > 99 ? '99+' : count));

let stop: (() => void) | undefined;
onMounted(() => (stop = subscribeToDatabaseNotificationsOpen(() => (open.value = true))));
onBeforeUnmount(() => stop?.());

// Every page carries the count, and the bell reloads it alone. UI SDK's live region reads out a rise that a poll finds.
usePolling(
    settings.pollingInterval ?? 0,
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
</script>

<template>
    <Sheet v-model:open="open">
        <SidebarMenu v-if="placement === 'sidebar'">
            <SidebarMenuItem>
                <SheetTrigger :aria-label="label" @pointerdown="load" @focus="load">
                    <template #render="{ props, children }">
                        <SidebarMenuButton v-bind="props"><component :is="children" /></SidebarMenuButton>
                    </template>
                    <AliasedIcon alias="topbarOpenDatabaseNotificationsButton" :fallback="BellIcon" />
                    <span>{{ t('notifications.heading') }}</span>
                </SheetTrigger>
                <SidebarMenuBadge v-if="count > 0" class="tabular-nums">{{ shown }}</SidebarMenuBadge>
            </SidebarMenuItem>
        </SidebarMenu>
        <NameTip v-else :name="label" :container="body">
            <template #render="{ props: named }">
                <SheetTrigger v-bind="named" @pointerdown="load" @focus="load">
                    <template #render="{ props, children }">
                        <Button variant="ghost" size="icon-sm" class="relative" v-bind="props">
                            <component :is="children" />
                        </Button>
                    </template>
                    <AliasedIcon alias="topbarOpenDatabaseNotificationsButton" :fallback="BellIcon" />
                    <Badge
                        v-if="count > 0"
                        aria-hidden="true"
                        class="pointer-events-none absolute -end-1.5 -top-1.5 h-4 min-w-4 px-1 tabular-nums"
                        >{{ shown }}</Badge
                    >
                </SheetTrigger>
            </template>
        </NameTip>
        <!-- The whole width of a phone, where the drawer is the page, and a sheet from `sm`. -->
        <SheetContent
            class="gap-0 data-[side=left]:w-full data-[side=left]:sm:max-w-105 data-[side=right]:w-full data-[side=right]:sm:max-w-105"
        >
            <PartSuspense>
                <DatabaseNotifications :open="open" @close="open = false" />
                <template #fallback>
                    <SheetHeader class="border-b pe-12">
                        <SheetTitle>{{ t('notifications.heading') }}</SheetTitle>
                    </SheetHeader>
                </template>
            </PartSuspense>
        </SheetContent>
    </Sheet>
</template>
