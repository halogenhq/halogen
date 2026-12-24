<script setup lang="ts">
import { useId } from 'vue';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

defineProps<{ label: string; items: { value: string; label: string }[]; value: string }>();
defineEmits<{ 'update:value': [value: string] }>();
const id = useId();
</script>

<template>
    <div class="flex flex-col gap-2">
        <Label :for="id">{{ label }}</Label>
        <Select
            :items="items"
            :value="value"
            @update:value="(next: string | null) => $emit('update:value', next ?? '')"
        >
            <SelectTrigger :id="id" class="w-full"><SelectValue /></SelectTrigger>
            <SelectContent>
                <SelectGroup>
                    <SelectItem v-for="item in items" :key="item.value" :value="item.value">{{
                        item.label
                    }}</SelectItem>
                </SelectGroup>
            </SelectContent>
        </Select>
    </div>
</template>
