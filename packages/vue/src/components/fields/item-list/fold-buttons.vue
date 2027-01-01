<script setup lang="ts">
import type { Fold } from '@halogenhq/core/list-fields';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

const emit = defineEmits<{ fold: [fold: Fold] }>();
const t = useTranslator();
</script>

<template>
    <div class="flex flex-wrap justify-end gap-1">
        <Button type="button" variant="ghost" size="sm" @click="emit('fold', { open: false })">
            {{ t('forms.fields.repeater.collapse_all') }}
        </Button>
        <Button type="button" variant="ghost" size="sm" @click="emit('fold', { open: true })">
            {{ t('forms.fields.repeater.expand_all') }}
        </Button>
    </div>
</template>
