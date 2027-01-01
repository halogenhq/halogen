<script setup lang="ts">
import { hasSuffix, hasPrefix, type SelectChoice } from '@halogenhq/core/choices';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { InputGroupText } from '@/components/ui/input-group';

// Inside the control's box, as a text input's are. They aren't part of the select's value.
const { choice, side } = defineProps<{ choice: SelectChoice; side: 'prefix' | 'suffix' }>();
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
