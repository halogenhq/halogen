<script setup lang="ts">
import type { ColorColumn, ResourceRecord } from '@halogenhq/core';
import { colorsOf } from '@halogenhq/core/value-look';
import { CopyIcon } from '@lucide/vue';
import { computed } from 'vue';
import ColorSwatches from './color-swatches.vue';
import { Placeholder } from '@/components/columns/placeholder';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { copyText } from '@/lib/clipboard';

const { column, value } = defineProps<{ column: ColorColumn; value: unknown; record: ResourceRecord }>();

const t = useTranslator();
const colors = computed(() => colorsOf(value));
</script>

<template>
    <Placeholder v-if="!colors.length" />
    <span v-else class="inline-flex items-center gap-1.5">
        <ColorSwatches :colors="colors" :wrap="column.wrap" />
        <Button
            v-if="column.copyable"
            variant="ghost"
            size="icon-xs"
            :aria-label="t('table.copy', { label: column.label })"
            @click="copyText(colors.join(', '), t)"
        >
            <CopyIcon />
        </Button>
    </span>
</template>
