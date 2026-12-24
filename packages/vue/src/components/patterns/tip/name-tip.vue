<script setup lang="ts">
import { useShortcutHint } from '@ui-sdk/vue/shortcuts';
import { computed, h, inject } from 'vue';
import { Kbd } from '@/components/ui/kbd';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useIsHydrated } from '@/lib/use-hydrated';
import { DrawnText, SHARED_TIPS } from './context';

defineOptions({ inheritAttrs: false });

// Shows the name of a control that is an icon alone, with its shortcut. The `render` slot draws the control.
const { name, keys, container } = defineProps<{
    name: string;
    // The shortcut that does the same, in UI SDK's syntax.
    keys?: string;
    container?: HTMLElement;
}>();
defineSlots<{
    default?: () => unknown;
    render: (scope: { props: Record<string, unknown>; children: () => unknown }) => unknown;
}>();
const shared = inject(SHARED_TIPS, null);
// The server draws a closed tooltip in place, which the browser takes over before it moves.
const hydrated = useIsHydrated();
const place = computed(() => (hydrated.value ? container : undefined));
const { text: hint, ariaKeyshortcuts } = useShortcutHint(() => keys ?? '');
const said = () => [name, keys ? h(Kbd, null, () => hint.value) : null];

// The name is the control's own, so the tooltip doesn't say it again.
const named = (props: Record<string, unknown>) => ({
    ...props,
    'aria-describedby': undefined,
    'aria-labelledby': undefined,
});
const attributes = () => ({ 'aria-label': name, 'aria-keyshortcuts': keys ? ariaKeyshortcuts.value : undefined });
</script>

<template>
    <TooltipTrigger v-if="shared" :controller="shared.tip" :payload="said" v-bind="{ ...attributes(), ...$attrs }">
        <template #render="{ props, children }">
            <slot name="render" :props="named(props)" :children="children" />
        </template>
        <slot />
    </TooltipTrigger>
    <Tooltip v-else type="label">
        <TooltipTrigger v-bind="{ ...attributes(), ...$attrs }">
            <template #render="{ props, children }">
                <slot name="render" :props="named(props)" :children="children" />
            </template>
            <slot />
        </TooltipTrigger>
        <TooltipContent :container="place"><DrawnText :of="said" /></TooltipContent>
    </Tooltip>
</template>
