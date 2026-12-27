<script lang="ts">
import { CircleCheckIcon, CircleXIcon, InfoIcon, TriangleAlertIcon } from '@lucide/vue';

const STATUS_ICONS = {
    success: CircleCheckIcon,
    warning: TriangleAlertIcon,
    danger: CircleXIcon,
    info: InfoIcon,
};
</script>

<script setup lang="ts">
import { colorClass, type Action, type DatabaseNotification } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { MailIcon, MailOpenIcon, Trash2Icon } from '@lucide/vue';
import { computed, useId } from 'vue';
import Icon from '@/components/icon.vue';
import NotificationActions from '@/components/notification-actions.vue';
import { NameTip, Tip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import QuietButton from './quiet-button.vue';

const { stored } = defineProps<{ stored: DatabaseNotification }>();
const emit = defineEmits<{
    mark: [];
    remove: [];
    action: [action: Action, event: MouseEvent, run?: () => void];
    close: [];
}>();
const t = useTranslator();
const panel = usePanel();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const title = useId();
const notification = computed(() => stored.notification);
const date = computed(() =>
    formatDate(stored.createdAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
);
const iconClass = computed(() =>
    cn('mt-0.5 size-5 shrink-0', colorClass(notification.value.iconColor ?? notification.value.status, 'text')),
);
</script>

<template>
    <li class="flex gap-3 border-b px-4 pt-3 pb-2">
        <Icon v-if="notification.icon" :name="notification.icon" aria-hidden="true" :class="iconClass" />
        <component :is="STATUS_ICONS[notification.status]" v-else aria-hidden="true" :class="iconClass" />
        <div class="min-w-0 flex-1">
            <div class="flex items-baseline gap-3">
                <!-- A long word, such as a URL, breaks rather than widening the drawer, which fills a phone's screen. -->
                <p
                    :id="title"
                    :class="cn('min-w-0 flex-1 text-sm wrap-anywhere', stored.readAt ? 'font-normal' : 'font-semibold')"
                >
                    <span v-if="!stored.readAt" class="sr-only">{{ t('notifications.unread_label') }}{{ ' ' }}</span
                    >{{ notification.title
                    }}<span
                        v-if="!stored.readAt"
                        aria-hidden="true"
                        class="ms-2 inline-block size-2 rounded-full bg-primary align-middle forced-colors:bg-[CanvasText]"
                    />
                </p>
                <Tip v-if="date" :text="date.full">
                    <template #render="{ props, children }">
                        <time v-bind="props" :datetime="date.machine" class="shrink-0 text-xs text-muted-foreground"
                            ><component :is="children"
                        /></time>
                    </template>
                    {{ date.text }}
                </Tip>
            </div>
            <!-- Rendered from Markdown and sanitized on the server. -->
            <!-- eslint-disable vue/no-v-html -->
            <div
                v-if="notification.bodyHtml"
                class="rich-content wrap-anywhere text-muted-foreground"
                v-html="notification.bodyHtml"
            />
            <!-- eslint-enable vue/no-v-html -->
            <p v-else-if="notification.body" class="text-sm wrap-anywhere text-muted-foreground">
                {{ notification.body }}
            </p>
            <div class="mt-1 flex items-center gap-4">
                <div
                    role="group"
                    :aria-labelledby="title"
                    class="flex min-w-0 flex-1 flex-wrap items-center gap-x-4 gap-y-1"
                >
                    <NotificationActions
                        v-if="notification.actions"
                        :actions="notification.actions"
                        :panel-path="panel.path"
                        @action="(action, event, run) => emit('action', action, event, run)"
                        @close="emit('close')"
                    />
                </div>
                <!-- Each control names its notification, as the list repeats their labels. -->
                <div class="-me-1.5 flex shrink-0 gap-1">
                    <NameTip :name="t(stored.readAt ? 'notifications.mark_as_unread' : 'notifications.mark_as_read')">
                        <template #render="{ props }">
                            <QuietButton v-bind="props" :aria-describedby="title" @click="emit('mark')">
                                <MailIcon v-if="stored.readAt" aria-hidden="true" />
                                <MailOpenIcon v-else aria-hidden="true" />
                            </QuietButton>
                        </template>
                    </NameTip>
                    <NameTip :name="t('notifications.remove')">
                        <template #render="{ props }">
                            <QuietButton v-bind="props" :aria-describedby="title" @click="emit('remove')">
                                <Trash2Icon aria-hidden="true" />
                            </QuietButton>
                        </template>
                    </NameTip>
                </div>
            </div>
        </div>
    </li>
</template>
