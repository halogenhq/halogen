<script setup lang="ts">
import { GripVerticalIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';
import { Handle } from './parts';

defineProps<{ value: string; label: string; instructions: string }>();
const t = useTranslator();
</script>

<template>
    <NameTip :name="t('table.board.handle', { label })">
        <template #render="tip">
            <Handle
                :value="value"
                v-bind="tip.props"
                :aria-describedby="instructions"
                class="relative hit-area cursor-grab touch-none text-muted-foreground active:cursor-grabbing"
            >
                <template #render="{ props, children }">
                    <Button variant="ghost" size="icon-xs" v-bind="props"><component :is="children" /></Button>
                </template>
                <component :is="tip.children" />
            </Handle>
        </template>
        <GripVerticalIcon aria-hidden="true" />
    </NameTip>
</template>
