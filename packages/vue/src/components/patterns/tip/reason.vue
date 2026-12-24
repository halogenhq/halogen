<script setup lang="ts">
import { inject, useId } from 'vue';
import { Popover, PopoverTrigger } from '@/components/ui/popover';
import { REASON_DELAY, SHARED_TIPS } from './context';
import ReasonContent from './reason-content.vue';

defineOptions({ inheritAttrs: false });

// Why a trigger is disabled, which its description says, and a popover that a tap or Enter opens too, since a touch
// screen shows no tooltip.
const { text } = defineProps<{ text: string; container?: HTMLElement }>();
defineSlots<{
    default?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: () => unknown }) => unknown;
}>();
const shared = inject(SHARED_TIPS, null);
const id = useId();
</script>

<template>
    <template v-if="shared">
        <PopoverTrigger :controller="shared.reason" :payload="text" :aria-describedby="id" v-bind="$attrs">
            <template v-if="$slots.render" #render="{ props, children }">
                <slot name="render" :props="props" :children="children" />
            </template>
            <slot />
        </PopoverTrigger>
        <span :id="id" hidden>{{ text }}</span>
    </template>
    <Popover v-else open-on-hover :delay="REASON_DELAY">
        <PopoverTrigger :aria-describedby="id" v-bind="$attrs">
            <template v-if="$slots.render" #render="{ props, children }">
                <slot name="render" :props="props" :children="children" />
            </template>
            <slot />
        </PopoverTrigger>
        <span :id="id" hidden>{{ text }}</span>
        <ReasonContent :container="container">{{ text }}</ReasonContent>
    </Popover>
</template>
