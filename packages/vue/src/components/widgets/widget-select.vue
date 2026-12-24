<script setup lang="ts">
import { afterWrites } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { ChevronDownIcon } from '@lucide/vue';
import { SelectTrigger as QuietTrigger } from '@ui-sdk/vue/select';
import { ref } from 'vue';
import { Button } from '@/components/patterns/button';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { WidgetReload } from '@/components/widgets/widget-reload';

// A chart's filter or a stat's range. The reload waits for a save in flight, whose page would replace what loads before
// it, and the select shows the pick while it loads.
const { reload, queryKey, value } = defineProps<{
    label: string;
    reload: WidgetReload;
    queryKey: string;
    value: string;
    items: { value: string; label: string }[];
    // Without a box, beside a label that says what it is of.
    quiet?: boolean;
}>();

const picked = ref<string | null>(null);

async function pick(next: string | null) {
    if (!next || next === value) return;
    picked.value = next;
    await afterWrites();
    router.reload({
        only: [reload.prop],
        data: { [reload.name]: { [queryKey]: next } },
        onFinish: () => (picked.value = null),
    });
}
</script>

<template>
    <Select :items="items" :value="picked ?? value" @value-change="pick">
        <QuietTrigger v-if="quiet" :aria-label="label">
            <template #render="{ props, children }">
                <Button variant="ghost" size="sm" v-bind="props"><component :is="children" /></Button>
            </template>
            <SelectValue />
            <ChevronDownIcon aria-hidden="true" />
        </QuietTrigger>
        <SelectTrigger v-else :aria-label="label" size="sm">
            <SelectValue />
        </SelectTrigger>
        <SelectContent>
            <SelectGroup>
                <SelectItem v-for="item in items" :key="item.value" :value="item.value">{{ item.label }}</SelectItem>
            </SelectGroup>
        </SelectContent>
    </Select>
</template>
