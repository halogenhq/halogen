<script lang="ts">
export type Mark = 'errors' | 'missing' | 'none';
</script>

<script setup lang="ts">
import type { ContentLocale } from '@halogenhq/core';
import { CircleAlertIcon } from '@lucide/vue';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { NameTip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';

// The content locale that a list's or an infolist's translatable values show, which the server reads them in.
const { locales, marks = [] } = defineProps<{
    locales: readonly ContentLocale[];
    value: string;
    marks?: readonly Mark[];
}>();
const emit = defineEmits<{ change: [locale: string] }>();
const t = useTranslator();

function nameOf(label: string, mark: Mark | undefined) {
    if (mark === 'errors') return t('forms.locales.has_errors', { locale: label });
    if (mark === 'missing') return t('forms.locales.missing', { locale: label });
    return label;
}
</script>

<template>
    <div data-halogen-locale-switcher="" class="flex items-center gap-2">
        <span class="text-sm text-muted-foreground">{{ t('forms.locales.label') }}</span>
        <Segmented
            :aria-label="t('forms.locales.label')"
            size="sm"
            :value="value"
            @update:value="(locale: string) => emit('change', locale)"
        >
            <NameTip v-for="({ code, label }, index) in locales" :key="code" :name="nameOf(label, marks[index])">
                <template #render="{ props, children }">
                    <Segment
                        v-bind="props"
                        :value="code"
                        class="h-7 text-muted-foreground aria-pressed:text-foreground"
                    >
                        <component :is="children" />
                    </Segment>
                </template>
                {{ label }}
                <CircleAlertIcon v-if="marks[index] === 'errors'" aria-hidden="true" class="text-destructive" />
                <span
                    v-if="marks[index] === 'missing'"
                    aria-hidden="true"
                    class="size-1.5 rounded-full bg-muted-foreground"
                />
            </NameTip>
        </Segmented>
    </div>
</template>
