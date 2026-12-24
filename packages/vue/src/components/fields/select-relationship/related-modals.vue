<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const OptionFormDialog = lazyPart(() => import('@/components/fields/option-form.vue'));
const TableSelectDialog = lazyPart(() => import('@/components/fields/table-select.vue'));
</script>

<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import { ref } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';
import type { Related } from './use-related-search';

// The modals of a relationship select, which its buttons open: the related resource's form, which creates a record named
// as the user typed or edits the chosen one, and the table that it chooses from.
const { related } = defineProps<{
    related: Pick<Related, 'optionForm' | 'table' | 'params'>;
    chosen: SelectOption[];
    multiple: boolean;
    // What a multiple select holds at most.
    maxItems: number | null;
    // They show but can't be chosen.
    disabledOptions: string[];
}>();
const emit = defineEmits<{ saved: [option: SelectOption]; choose: [options: SelectOption[]] }>();
const t = useTranslator();

const form = ref<{ url: string; title: string; draft?: Record<string, string> }>();
const choosing = ref(false);

defineExpose({
    create: (query: string) => {
        const { url, query: type, label, titleAttribute } = related.optionForm;
        form.value = {
            url: `${url}${type}`,
            title: t('forms.fields.select.create_option', { label }),
            draft: titleAttribute ? { [titleAttribute]: query } : undefined,
        };
    },
    edit: (key: string) => {
        const { url, query: type, label } = related.optionForm;
        form.value = {
            url: `${url}/${encodeURIComponent(key)}${type}`,
            title: t('forms.fields.select.edit_option', { label }),
        };
    },
    choose: () => (choosing.value = true),
});
</script>

<template>
    <PartSuspense v-if="form">
        <OptionFormDialog v-bind="form" @saved="(option) => emit('saved', option)" @closed="form = undefined" />
    </PartSuspense>
    <PartSuspense v-if="choosing">
        <TableSelectDialog
            :url="related.table.url"
            :params="related.params"
            :title="t('forms.fields.select.table_open', { label: related.table.label })"
            :chosen="chosen"
            :multiple="multiple"
            :max-items="maxItems"
            :disabled-options="disabledOptions"
            @choose="(options) => emit('choose', options)"
            @closed="choosing = false"
        />
    </PartSuspense>
</template>
