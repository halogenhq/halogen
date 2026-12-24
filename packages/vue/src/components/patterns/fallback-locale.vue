<script setup lang="ts">
import { NameTip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';

// The locale that a translatable value came from where the shown content locale has none, beside the value.
const { locale } = defineProps<{ locale: string }>();
const t = useTranslator();
</script>

<template>
    <NameTip
        :name="t('forms.locales.fallback', { locale })"
        class="inline-flex shrink-0 rounded-sm border px-1 text-xs text-muted-foreground uppercase"
    >
        <template #render="{ props, children }">
            <span role="img" data-halogen-fallback-locale="" v-bind="props"><component :is="children" /></span>
        </template>
        <template #default>{{ locale }}</template>
    </NameTip>
</template>
