<script setup lang="ts">
import { computed, inject, useId } from 'vue';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useIsHydrated } from '@/lib/use-hydrated';
import { DrawnText, SHARED_TIPS } from './context';

defineOptions({ inheritAttrs: false });

// The `render` slot draws the element that shows the tooltip, a button without one.
const { text, type, container } = defineProps<{
    text?: string;
    // Whether the text names its trigger, which has no name of its own, or describes it.
    type?: 'label' | 'description';
    // Where the tooltip renders, when a place can't hold it beside its trigger.
    container?: HTMLElement;
}>();
const slots = defineSlots<{
    default?: () => unknown;
    text?: () => unknown;
    render?: (scope: { props: Record<string, unknown>; children: () => unknown }) => unknown;
}>();
const shared = inject(SHARED_TIPS, null);
// The server draws a closed tooltip in place, which the browser takes over before it moves.
const hydrated = useIsHydrated();
const place = computed(() => (hydrated.value ? container : undefined));
const id = useId();
const said = () => slots.text?.() ?? text;

// A shared tooltip refers to the trigger that opened it alone, so each one is named or described by its own copy.
const referring = (props: Record<string, unknown>) => ({
    ...props,
    'aria-describedby': undefined,
    [type === 'label' ? 'aria-labelledby' : 'aria-describedby']: id,
});
</script>

<template>
    <Tooltip v-if="!shared" :type="type">
        <TooltipTrigger v-bind="$attrs">
            <template v-if="$slots.render" #render="{ props, children }">
                <slot name="render" :props="props" :children="children" />
            </template>
            <slot />
        </TooltipTrigger>
        <TooltipContent :container="place"><DrawnText :of="said" /></TooltipContent>
    </Tooltip>
    <template v-else>
        <TooltipTrigger :controller="shared.tip" :payload="said" v-bind="$attrs">
            <template #render="{ props, children }">
                <slot name="render" :props="referring(props)" :children="children">
                    <button v-bind="referring(props)"><component :is="children" /></button>
                </slot>
            </template>
            <slot />
        </TooltipTrigger>
        <span :id="id" hidden><DrawnText :of="said" /></span>
    </template>
</template>
