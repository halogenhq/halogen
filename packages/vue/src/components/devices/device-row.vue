<script setup lang="ts">
import type { Device } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { MonitorIcon, SmartphoneIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Badge } from '@/components/ui/badge';
import { Item, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { device } = defineProps<{ device: Device }>();
const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const active = computed(() =>
    device.isCurrent
        ? null
        : formatDate(device.lastActiveAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
);
const name = computed(() => {
    const { browser, system } = device;
    if (!browser && !system) return t('auth.devices.unknown');
    if (!system) return browser ?? '';
    return t('auth.devices.name', { browser: browser ?? t('auth.devices.unknown_browser'), system });
});
</script>

<template>
    <Item v-bind="{ role: 'listitem' }" class="items-start gap-3 border-0 p-0">
        <ItemMedia variant="icon" class="text-muted-foreground">
            <SmartphoneIcon v-if="device.kind === 'mobile'" aria-hidden="true" />
            <MonitorIcon v-else aria-hidden="true" />
        </ItemMedia>
        <ItemContent class="min-w-0">
            <ItemTitle class="flex-wrap">
                {{ name }}
                <Badge v-if="device.isCurrent" variant="outline">{{ t('auth.devices.current') }}</Badge>
            </ItemTitle>
            <ItemDescription class="wrap-anywhere">
                {{ device.ipAddress && active ? `${device.ipAddress} · ` : device.ipAddress }}
                <time v-if="active" :datetime="active.machine" :title="active.full">{{
                    t('auth.devices.last_active', { time: active.text })
                }}</time>
            </ItemDescription>
        </ItemContent>
    </Item>
</template>
