<script setup lang="ts">
import { endSession, errorMessage, isUnauthenticated, requestJson, type CustomPageProps } from '@halogenhq/core';
import { Button, Input, toast } from '@halogenhq/vue';
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import type { ScanToShipProps } from '../scan-to-ship.schema';

defineOptions({
    layout: ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    }),
});

const page = defineProps<CustomPageProps<ScanToShipProps>>();
const number = ref('');

async function ship() {
    try {
        const { message } = await requestJson<{ message: string }>({
            method: 'post',
            url: page.props.shipUrl,
            data: { number: number.value },
        });
        number.value = '';
        void toast({ status: 'success', title: message });
        router.reload({ only: ['props'] });
    } catch (failure) {
        if (isUnauthenticated(failure)) return endSession(failure);
        void toast({ status: 'danger', title: errorMessage(failure) ?? 'The order didn’t ship. Scan it again.' });
    }
}
</script>

<template>
    <form class="flex gap-2" @submit.prevent="ship">
        <Input aria-label="Order number" autofocus :value="number" @value-change="number = $event" />
        <Button type="submit">Ship</Button>
    </form>
    <ul>
        <li v-for="order in props.shipped" :key="order.number">{{ order.number }}</li>
    </ul>
</template>
