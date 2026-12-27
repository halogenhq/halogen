<script setup lang="ts">
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { InputGroupText } from '@/components/ui/input-group';
import { hasPrefix, hasSuffix, type Choice } from './choice';

// Inside the control's box, as a text input's are. They aren't part of the select's value.
const { choice, side } = defineProps<{ choice: Choice; side: 'prefix' | 'suffix' }>();
const shown = computed(() => (side === 'prefix' ? hasPrefix(choice) : hasSuffix(choice)));
const icon = computed(() => (side === 'prefix' ? choice.affixes?.prefixIcon : choice.affixes?.suffixIcon));
</script>

<template>
    <InputGroupText v-if="shown" class="shrink-0">
        <bdi v-if="side === 'prefix' && choice.affixes?.prefix">{{ choice.affixes?.prefix }}</bdi>
        <Icon v-if="icon" :name="icon" aria-hidden="true" />
        <bdi v-if="side === 'suffix' && choice.affixes?.suffix">{{ choice.affixes?.suffix }}</bdi>
    </InputGroupText>
</template>
