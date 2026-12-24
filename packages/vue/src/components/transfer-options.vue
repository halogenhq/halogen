<script setup lang="ts">
import type { Component, FormStore } from '@halogenhq/core';
import { onBeforeUnmount, onMounted } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { useFormStore } from '@/lib/use-form-store';

// The options that an export or an import asks for, in the dialog's form beside its own fields.
const { components, url, resourceUrl } = defineProps<{
    components: Component[];
    // The export's or the import's endpoint, under which the fields ask the server.
    url: string;
    // The resource's URL, or a relation manager's.
    resourceUrl: string;
}>();
// The dialog reads the values from it, and gives it their errors.
const emit = defineEmits<{ store: [store: FormStore | undefined] }>();
const store = useFormStore(() => ({ components, operation: 'create', live: { url: `${url}/form-state` } }));
onMounted(() => emit('store', store));
onBeforeUnmount(() => emit('store', undefined));
</script>

<template>
    <FormRenderer :store="store" :resource-url="resourceUrl" :options-url="url" :columns="{}" />
</template>
