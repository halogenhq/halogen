<script setup lang="ts">
import { widgetNames, type Widget } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { ChevronDownIcon } from '@lucide/vue';
import { computed, useId } from 'vue';
import { useFold } from './use-fold';
import { Button } from '@/components/patterns/button';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { widgets } = defineProps<{ widgets: Widget[] }>();

const t = useTranslator();
const locale = useFormattingLocale();
const { shown, toggle } = useFold();
const id = useId();
const page = usePage();
const names = computed(() => widgetNames(widgets, page.props));
const label = computed(() => {
    if (names.value.length === 0) return t(shown.value ? 'widgets.hide_unnamed' : 'widgets.show_unnamed');
    const named = { headings: new Intl.ListFormat(locale.value).format(names.value) };
    return t(shown.value ? 'widgets.hide' : 'widgets.show', named);
});
</script>

<template>
    <div class="flex flex-col gap-2">
        <Button
            variant="ghost"
            class="-ms-2.75 max-w-full self-start text-muted-foreground max-sm:-my-2"
            :aria-expanded="shown"
            :aria-controls="shown ? id : undefined"
            @click="toggle"
        >
            <ChevronDownIcon aria-hidden="true" :class="shown ? 'rotate-180' : undefined" />
            <span class="truncate">{{ label }}</span>
        </Button>
        <div v-if="shown" :id="id"><slot /></div>
    </div>
</template>
