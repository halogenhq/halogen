<script setup lang="ts">
import { mergeProps, nextTick } from 'vue';
import { Button, type ButtonSize } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';

defineOptions({ inheritAttrs: false });

// A button of a list's item. One that moves the item keeps the focus, and so does one that can't move it further, which
// a disabled one would drop.
const { size = 'icon-sm' } = defineProps<{ label: string; disabled?: boolean; size?: ButtonSize }>();
const emit = defineEmits<{ click: [event: MouseEvent] }>();

async function press(event: MouseEvent) {
    const button = event.currentTarget as HTMLElement;
    emit('click', event);
    await nextTick();
    if (document.activeElement === document.body) button.focus();
}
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
                @click="press"
            >
                <component :is="children" />
            </Button>
        </template>
        <slot />
    </NameTip>
</template>
