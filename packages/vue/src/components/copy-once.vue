<script setup lang="ts">
import type { RevealedValue } from '@halogenhq/core';
import { CopyIcon } from '@lucide/vue';
import { useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

// What a dialog shows of values that the server never shows again, each with a button that copies it.
defineProps<{ title: string; description: string; values: RevealedValue[] }>();
const emit = defineEmits<{ done: [] }>();
const t = useTranslator();
const id = useId();
</script>

<template>
    <DialogHeader>
        <DialogTitle>{{ title }}</DialogTitle>
        <DialogDescription>{{ description }}</DialogDescription>
    </DialogHeader>
    <FieldGroup>
        <Field v-for="({ label, value }, index) in values" :key="index">
            <FieldLabel :for="`${id}-${index}`">{{ label }}</FieldLabel>
            <div class="flex gap-2">
                <Input :id="`${id}-${index}`" :value="value" readonly class="font-mono" />
                <Button
                    variant="outline"
                    size="icon"
                    :aria-label="t('table.copy', { label })"
                    @click="copyText(value, t)"
                >
                    <CopyIcon aria-hidden="true" />
                </Button>
            </div>
        </Field>
    </FieldGroup>
    <DialogFooter>
        <Button @click="emit('done')">{{ t('ai.tokens.done') }}</Button>
    </DialogFooter>
</template>
