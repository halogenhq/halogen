<script setup lang="ts">
import { ActionIcon } from '@/components/actions/builtin-actions';
import type { DrawnTrigger } from './draw';
import LoadedBadge from './loaded-badge.vue';
import TriggerContent from './trigger-content.vue';

const { trigger } = defineProps<{ trigger: DrawnTrigger }>();
</script>

<template>
    <TriggerContent :view="trigger.view" :look="trigger.action" :label="trigger.label">
        <template v-if="trigger.hasIcon" #icon>
            <ActionIcon :action="trigger.action" :class="trigger.iconClass" />
        </template>
        <template v-if="trigger.action.countBadge" #badge>
            <LoadedBadge :action="trigger.action" :inline="trigger.view !== 'iconButton'" />
        </template>
    </TriggerContent>
</template>
