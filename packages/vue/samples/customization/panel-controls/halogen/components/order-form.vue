<script setup lang="ts">
import type { Component } from '@halogenhq/core';
import { Button, FormRenderer, useFormSelector, useFormStore } from '@halogenhq/vue';

const { components } = defineProps<{ components: Component[] }>();

const store = useFormStore(() => ({ components, operation: 'create' }));
const processing = useFormSelector(store, (form) => form.processing);
</script>

<template>
    <form @submit.prevent="store.submit('post', '/admin/orders')">
        <FormRenderer :store="store" resource-url="/admin/orders" />
        <Button type="submit" :disabled="processing">Save</Button>
    </form>
</template>
