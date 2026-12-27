<script lang="ts">
import { toggleVariants } from '@/components/ui/toggle';
import { cn } from '@/lib/cn';

// Dimmed while the tool is unavailable. On a coarse pointer a tool is a target high, and keeps its width, at which a
// phone's toolbar still shows its first group of tools.
export const toolClass = cn(
    toggleVariants({ size: 'sm' }),
    'focus-visible:ring-ring/50 aria-disabled:opacity-50 pointer-coarse:h-11',
);
</script>

<script setup lang="ts">
import { Toggle } from '@ui-sdk/vue/toggle';
import { ToolbarButton } from '@ui-sdk/vue/toolbar';
import { NameTip } from '@/components/patterns/tip';

// A toggle while it says whether its format is on, or else a button. One that is unavailable, such as undo with nothing
// to undo, stays focusable, as a toolbar's items do.
const { pressed = undefined } = defineProps<{
    label: string;
    // Its shortcut, in UI SDK's syntax.
    keys?: string;
    pressed?: boolean;
    unavailable?: boolean;
}>();
const emit = defineEmits<{ run: [] }>();
</script>

<template>
    <NameTip :name="label" :keys="keys">
        <template #render="{ props, children }">
            <!-- A press on a tool would otherwise move the focus away from the editor's selection. -->
            <Toggle
                v-if="pressed !== undefined"
                v-bind="props"
                :pressed="pressed"
                :disabled="unavailable"
                :class="toolClass"
                @mousedown.prevent
                @pressed-change="emit('run')"
            >
                <component :is="children" />
            </Toggle>
            <ToolbarButton
                v-else
                v-bind="props"
                :disabled="unavailable"
                :class="toolClass"
                @mousedown.prevent
                @click="emit('run')"
            >
                <component :is="children" />
            </ToolbarButton>
        </template>
        <slot />
    </NameTip>
</template>
