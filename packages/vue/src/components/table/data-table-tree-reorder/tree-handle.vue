<script setup lang="ts">
import { GripVerticalIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { NameTip, Reason } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';
import { parts } from './parts';

const { title } = defineProps<{ value: string; title: string; fixed: boolean; instructions: string }>();
const t = useTranslator();
const name = computed(() => t('forms.fields.sortable.handle', { label: title }));
</script>

<template>
    <Reason v-if="fixed" :text="t('table.tree.fixed', { title })">
        <template #render="{ props, children }">
            <Button
                v-bind="props"
                variant="ghost"
                size="icon-sm"
                :aria-label="name"
                aria-disabled="true"
                class="opacity-50"
            >
                <component :is="children" />
            </Button>
        </template>
        <GripVerticalIcon aria-hidden="true" />
    </Reason>
    <NameTip v-else :name="name">
        <template #render="{ props, children }">
            <parts.Handle
                v-bind="props"
                :value="value"
                :label="title"
                :aria-describedby="instructions"
                class="cursor-grab touch-none active:cursor-grabbing"
            >
                <template #render="handle">
                    <Button v-bind="handle.props" variant="ghost" size="icon-sm">
                        <component :is="handle.children" />
                    </Button>
                </template>
                <component :is="children" />
            </parts.Handle>
        </template>
        <GripVerticalIcon aria-hidden="true" />
    </NameTip>
</template>
