<script setup lang="ts">
import { isBlankText, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH } from '@halogenhq/core';
import { ref, useId } from 'vue';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { useTranslator } from '@/lib/i18n';

// How much an arrow key changes the width, in pixels.
const WIDTH_STEP = 16;

// An empty field gives the column its own width again.
defineProps<{ width: number | undefined; label: string }>();
const emit = defineEmits<{ width: [width: number | undefined] }>();
const t = useTranslator();
const id = useId();
const typed = ref<string | null>(null);

function commit() {
    if (typed.value === null) return;
    const value = Number(typed.value);
    emit('width', isBlankText(typed.value) || !Number.isFinite(value) ? undefined : value);
    typed.value = null;
}
</script>

<template>
    <div class="flex flex-col gap-1.5">
        <Label :for="id">{{ label }}</Label>
        <Input
            :id="id"
            type="number"
            inputmode="numeric"
            :min="MIN_COLUMN_WIDTH"
            :max="MAX_COLUMN_WIDTH"
            :step="WIDTH_STEP"
            :placeholder="t('table.layout.auto')"
            :model-value="typed ?? (width === undefined ? '' : String(width))"
            @update:model-value="(next) => (typed = String(next ?? ''))"
            @blur="commit"
            @keydown.enter="commit"
        />
    </div>
</template>
