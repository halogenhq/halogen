<script setup lang="ts">
import type { ResourceRecord } from '@halogenhq/core';
import { computed } from 'vue';
import { visit, type DashboardFiltersProps } from './props';
import FormRenderer from '@/components/form/form-renderer.vue';
import { FieldGroup } from '@/components/ui/field';
import { applied, FILTERS_ROW } from '@/components/widgets/dashboard-filters-loading';
import { useFormStore } from '@/lib/use-form-store';
import { useTranslator } from '@/lib/i18n';

const { dashboard, values, errors, inline = false } = defineProps<DashboardFiltersProps & { inline?: boolean }>();
const emit = defineEmits<{ applied: [] }>();

const t = useTranslator();
const form = computed(() => dashboard.filters!);
const store = useFormStore(() => ({
    components: form.value.components,
    operation: 'create',
    record: values as ResourceRecord,
    errors,
}));

function apply() {
    visit(dashboard, applied(store.getSnapshot().submitted));
    emit('applied');
}
</script>

<template>
    <form
        :aria-label="t('widgets.filters.label')"
        novalidate
        :class="inline ? FILTERS_ROW : undefined"
        @submit.prevent="apply"
    >
        <template v-if="inline">
            <FormRenderer
                :store="store"
                :resource-url="dashboard.url"
                :option-labels="optionLabels"
                :columns="form.columns"
                row
            />
            <div class="flex flex-none gap-2"><slot /></div>
        </template>
        <FieldGroup v-else>
            <FormRenderer
                :store="store"
                :resource-url="dashboard.url"
                :option-labels="optionLabels"
                :columns="form.columns"
            />
            <slot />
        </FieldGroup>
    </form>
</template>
