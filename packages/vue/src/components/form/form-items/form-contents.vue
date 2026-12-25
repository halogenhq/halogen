<script setup lang="ts">
import type { BuiltinComponent, FormStore } from '@halogenhq/core';
import { sectionHeadings } from '@halogenhq/core/form-layout';
import TableOfContents from '@/components/layouts/table-of-contents.vue';
import { useFormSelector } from '@/lib/use-form-store';

// A form whose sections sit beside each other in a row, from its flex's size, shows them all at once and hides it. It
// stays in the form's chunk: a chunk of its own would cost Edit a request for about a kilobyte.
const { store } = defineProps<{ store: FormStore }>();
const headings = useFormSelector(store, (form, shown) => sectionHeadings(form.components, shown, form.operation));
const row = useFormSelector(store, (form) =>
    form.components.find(
        (component): component is Extract<BuiltinComponent, { component: 'Flex' }> => component.component === 'Flex',
    ),
);
</script>

<template>
    <TableOfContents :headings="headings" :hidden-from="row ? (row.from ?? 'default') : undefined" />
</template>
