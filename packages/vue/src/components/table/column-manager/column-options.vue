<script setup lang="ts">
import { ArrowDownIcon, ArrowUpIcon, EllipsisVerticalIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';
import WidthField from './width-field.vue';

// The width is a field, which a menu can't hold.
const { label, name, group } = defineProps<{
    label: string;
    name: string;
    group: string[];
    width: number | undefined;
}>();
const emit = defineEmits<{ width: [width: number | undefined]; move: [offset: -1 | 1] }>();
const t = useTranslator();
const place = computed(() => group.indexOf(name));
const moves = computed(() => [
    {
        offset: -1 as const,
        text: t('table.layout.move_up', { label }),
        icon: ArrowUpIcon,
        disabled: place.value <= 0,
    },
    {
        offset: 1 as const,
        text: t('table.layout.move_down', { label }),
        icon: ArrowDownIcon,
        disabled: place.value < 0 || place.value === group.length - 1,
    },
]);
</script>

<template>
    <Popover>
        <Tooltip type="label">
            <TooltipTrigger>
                <template #render="tip">
                    <PopoverTrigger v-bind="tip.props">
                        <template #render="{ props, children }">
                            <Button variant="ghost" size="icon-xs" v-bind="props"><component :is="children" /></Button>
                        </template>
                        <component :is="tip.children" />
                    </PopoverTrigger>
                </template>
                <EllipsisVerticalIcon aria-hidden="true" />
            </TooltipTrigger>
            <TooltipContent>{{ t('table.layout.options', { label }) }}</TooltipContent>
        </Tooltip>
        <PopoverContent align="end" :aria-label="label" class="w-60 gap-3 p-3">
            <WidthField
                :width="width"
                :label="t('table.layout.width', { label })"
                @width="(next) => emit('width', next)"
            />
            <div class="flex flex-col gap-2">
                <Button
                    v-for="move in moves"
                    :key="move.offset"
                    variant="outline"
                    size="sm"
                    class="justify-start"
                    focusable-when-disabled
                    :disabled="move.disabled"
                    @click="emit('move', move.offset)"
                >
                    <component :is="move.icon" aria-hidden="true" />
                    <span class="truncate">{{ move.text }}</span>
                </Button>
            </div>
        </PopoverContent>
    </Popover>
</template>
