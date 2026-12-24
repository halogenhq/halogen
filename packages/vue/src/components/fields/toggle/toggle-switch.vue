<script setup lang="ts">
import { colorClass, type Icon as IconName, type Toggle } from '@halogenhq/core';
import { computed, type HTMLAttributes } from 'vue';
import Icon from '@/components/icon.vue';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/cn';

interface Props extends Pick<Toggle, 'onColor' | 'offColor'> {
    // Names of icons, whose type is a union too long for TypeScript to take twice.
    onIcon?: string | null;
    offIcon?: string | null;
    checked: boolean;
    class?: HTMLAttributes['class'];
}

defineOptions({ inheritAttrs: false });

// The registry's switch, whose track takes `onColor` or `offColor` where the look sets one, and whose thumb shows
// `onIcon` or `offIcon` for the current state. A toggle field and a toggle column share it.
const { onIcon, offIcon, onColor, offColor, checked, class: className } = defineProps<Props>();
const icon = computed(() => (checked ? onIcon : offIcon));
const color = computed(() => (checked ? onColor : offColor));
</script>

<template>
    <span class="relative inline-flex w-fit shrink-0">
        <!-- One colour at a time, since each binds the one tone that the track reads. -->
        <Switch
            v-bind="$attrs"
            :checked="checked"
            :class="cn(color && colorClass(color, checked ? 'checked' : 'unchecked'), className)"
        />
        <!-- The thumb's middle: its size follows the panel's text, where its track is fixed. -->
        <span
            v-if="icon"
            aria-hidden="true"
            data-slot="toggle-icon"
            :class="
                cn(
                    'pointer-events-none absolute top-1/2 flex size-2.5 -translate-1/2 rtl:translate-x-1/2 [&>svg]:size-full',
                    checked ? 'start-[calc(--spacing(6)-1px)]' : 'start-[calc(--spacing(2)+1px)]',
                    colorClass(color ?? (checked ? 'primary' : 'gray'), 'solidText'),
                )
            "
        >
            <Icon :name="icon as IconName" />
        </span>
    </span>
</template>
