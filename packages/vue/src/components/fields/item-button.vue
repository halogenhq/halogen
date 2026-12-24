<script setup lang="ts">
import { mergeProps } from 'vue';
import { Button, type ButtonSize } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';

defineOptions({ inheritAttrs: false });

// A button of a list's item. One that can't move it further keeps the focus, which a disabled one would drop.
const { size = 'icon-sm' } = defineProps<{ label: string; disabled?: boolean; size?: ButtonSize }>();
const emit = defineEmits<{ click: [event: MouseEvent] }>();
</script>

<template>
    <NameTip :name="label">
        <template #render="{ props, children }">
            <Button
                v-bind="mergeProps(props, $attrs)"
                type="button"
                variant="ghost"
                :size="size"
                :disabled="disabled"
                focusable-when-disabled
                @click="(event: MouseEvent) => emit('click', event)"
            >
                <component :is="children" />
            </Button>
        </template>
        <slot />
    </NameTip>
</template>
