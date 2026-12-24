<script setup lang="ts">
import type { PhoneFormat } from '@halogenhq/core';
import { formatPhone, phoneUri } from '@halogenhq/core/phone';
import { computed } from 'vue';

// A phone number in `format`, with a link that calls it unless something around it has the click. A text that isn't a
// number shows as it is.
const { value, format, linked } = defineProps<{ value: string; format: PhoneFormat; linked: boolean }>();
const number = computed(() => formatPhone(value, format));
</script>

<template>
    <template v-if="!number">{{ value }}</template>
    <bdi v-else-if="linked" dir="ltr">{{ number }}</bdi>
    <a
        v-else
        :href="phoneUri(value)"
        class="relative hit-area rounded-sm underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        ><bdi dir="ltr">{{ number }}</bdi></a
    >
</template>
