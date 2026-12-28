<script lang="ts">
export type Mark = 'errors' | 'missing' | 'none';
</script>

<script setup lang="ts">
import type { ContentLocale } from '@halogenhq/core';
import { CircleAlertIcon } from '@lucide/vue';
import { RequiredMark } from '@/components/fields/field-label';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { NameTip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';

// The content locale that a list's or an infolist's translatable values show, which the server reads them in.
const {
    locales,
    marks = [],
    required = [],
} = defineProps<{
    locales: readonly ContentLocale[];
    value: string;
    marks?: readonly Mark[];
    // The codes of those that a field needs a value in.
    required?: readonly string[];
}>();
const emit = defineEmits<{ change: [locale: string] }>();
const t = useTranslator();

function nameOf({ code, label }: ContentLocale, mark: Mark | undefined) {
    const locale = required.includes(code) ? t('forms.locales.required', { locale: label }) : label;
    if (mark === 'errors') return t('forms.locales.has_errors', { locale });
    if (mark === 'missing') return t('forms.locales.missing', { locale });
    return locale;
}
</script>

<template>
    <div data-halogen-locale-switcher="" class="flex flex-wrap items-center gap-2">
        <span class="text-sm text-muted-foreground">{{ t('forms.locales.label') }}</span>
        <Segmented
            :aria-label="t('forms.locales.label')"
            size="sm"
            :value="value"
            @update:value="(locale: string) => emit('change', locale)"
        >
            <NameTip v-for="(locale, index) in locales" :key="locale.code" :name="nameOf(locale, marks[index])">
                <template #render="{ props, children }">
                    <Segment
                        v-bind="props"
                        :value="locale.code"
                        class="h-7 text-muted-foreground aria-pressed:text-foreground"
                    >
                        <component :is="children" />
                    </Segment>
                </template>
                {{ locale.label }}
                <RequiredMark v-if="required.includes(locale.code)" />
                <CircleAlertIcon v-if="marks[index] === 'errors'" aria-hidden="true" class="text-destructive" />
                <span
                    v-if="marks[index] === 'missing'"
                    aria-hidden="true"
                    class="size-1.5 rounded-full bg-muted-foreground forced-colors:bg-[CanvasText]"
                />
            </NameTip>
        </Segmented>
        <slot />
    </div>
</template>
