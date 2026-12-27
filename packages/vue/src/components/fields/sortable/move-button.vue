<script setup lang="ts">
import { Button, type ButtonSize } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { parts } from './parts';

const { size = 'icon-sm' } = defineProps<{ value: string; by: number; name: string; size?: ButtonSize }>();
</script>

<template>
    <NameTip :name="name">
        <template #render="{ props, children }">
            <parts.Move v-bind="props" :value="value" :by="by">
                <template #render="move">
                    <Button
                        v-bind="move.props"
                        type="button"
                        variant="ghost"
                        :size="size"
                        :disabled="move.state.disabled"
                        focusable-when-disabled
                    >
                        <component :is="move.children" />
                    </Button>
                </template>
                <component :is="children" />
            </parts.Move>
        </template>
        <slot />
    </NameTip>
</template>
