<script setup lang="ts">
import { CheckIcon, CopyIcon } from '@lucide/vue';
import { onScopeDispose, ref, type HTMLAttributes } from 'vue';
import { Button, type ButtonVariants } from '@/components/ui/button';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

const {
    value,
    variant = 'ghost',
    size = 'icon-xs',
    class: className,
} = defineProps<{
    value: string;
    variant?: ButtonVariants['variant'];
    size?: ButtonVariants['size'];
    class?: HTMLAttributes['class'];
}>();

const copied = ref(false);
let timeout: ReturnType<typeof setTimeout> | undefined;

function copy() {
    navigator.clipboard
        .writeText(value)
        .then(() => {
            copied.value = true;
            clearTimeout(timeout);
            timeout = setTimeout(() => (copied.value = false), 2000);
        })
        .catch(() => {});
}

onScopeDispose(() => clearTimeout(timeout));
</script>

<template>
    <Button
        data-slot="code-block-copy-button"
        :data-copied="copied || undefined"
        :variant="variant"
        :size="size"
        :aria-label="copied ? 'Copied' : 'Copy'"
        :class="cn(className)"
        v-bind="$attrs"
        @click="copy"
    >
        <CheckIcon v-if="copied" />
        <CopyIcon v-else />
    </Button>
    <span aria-live="polite" class="sr-only">{{ copied ? 'Copied' : '' }}</span>
</template>
