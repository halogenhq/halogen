<script setup lang="ts">
import { colorClass } from '@halogenhq/core';
import { forValue } from '@halogenhq/core/table';
import type { TextFormat } from '@halogenhq/core/value-look';
import { computed } from 'vue';
import FormattedText from './formatted-text.vue';
import Icon from '@/components/icon.vue';
import StatusBadge from '@/components/patterns/status-badge.vue';

const { format, item, last } = defineProps<{ format: TextFormat; item: unknown; last?: boolean }>();

const tone = computed(() => forValue(format.colors, item)?.color ?? format.color ?? undefined);
const textClass = computed(() => {
    if (tone.value) return colorClass(tone.value, 'text');
    return format.numeric && Number(item) === 0 ? 'text-muted-foreground' : undefined;
});
</script>

<template>
    <StatusBadge v-if="format.badge" :color="tone ?? 'gray'">
        <template v-if="format.badgeIcon" #icon>
            <Icon :name="format.badgeIcon" aria-hidden="true" data-icon="inline-start" />
        </template>
        {{ format.prefix }}<FormattedText :format="format" :item="item" />{{ format.suffix }}
    </StatusBadge>
    <!-- A value keeps its own direction on a page that reads the other way. -->
    <template v-else>
        <bdi :class="textClass"
            >{{ format.prefix }}<FormattedText :format="format" :item="item" />{{ format.suffix }}</bdi
        >{{ last ? '' : ', ' }}
    </template>
</template>
