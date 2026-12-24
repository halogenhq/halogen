<script setup lang="ts">
import { GripVerticalIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';
import { parts } from './parts';

// Named after the item's `label`.
const { size = 'sm' } = defineProps<{
    value: string;
    label: string;
    // The id of the list's `SortableInstructions`.
    instructions: string;
    // `xs` fits inside a chip.
    size?: 'xs' | 'sm';
}>();
const t = useTranslator();
</script>

<template>
    <NameTip :name="t('forms.fields.sortable.handle', { label })">
        <template #render="{ props, children }">
            <parts.Handle
                v-bind="props"
                :value="value"
                :label="label"
                :aria-describedby="instructions"
                class="cursor-grab touch-none active:cursor-grabbing"
            >
                <template #render="handle">
                    <Button v-bind="handle.props" variant="ghost" :size="`icon-${size}`">
                        <component :is="handle.children" />
                    </Button>
                </template>
                <component :is="children" />
            </parts.Handle>
        </template>
        <GripVerticalIcon aria-hidden="true" />
    </NameTip>
</template>
