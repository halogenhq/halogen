<script setup lang="ts">
import { PlusIcon } from '@lucide/vue';
import ItemButton from '@/components/fields/item-button.vue';

// Named after the item that it follows.
defineProps<{ label: string }>();
const emit = defineEmits<{ click: [] }>();
</script>

<template>
    <div class="flex justify-center pt-3">
        <ItemButton :label="label" @click="emit('click')"><PlusIcon /></ItemButton>
    </div>
</template>
