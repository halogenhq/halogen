<script setup lang="ts">
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

// The choice of a rule's constraint, of its operator or of a named range of days.
const { label, items, value } = defineProps<{
    label: string;
    items: { value: string; label: string }[];
    value: string | null;
}>();
defineEmits<{ change: [value: string | null] }>();
</script>

<template>
    <Select :items="items" :value="value" @value-change="(next: string | null) => $emit('change', next)">
        <SelectTrigger :aria-label="label" class="min-w-32 flex-1"><SelectValue :placeholder="label" /></SelectTrigger>
        <SelectContent>
            <SelectGroup>
                <SelectItem v-for="item in items" :key="item.value" :value="item.value">{{ item.label }}</SelectItem>
            </SelectGroup>
        </SelectContent>
    </Select>
</template>
