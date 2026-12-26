<script setup lang="ts">
import type { ActivityChange } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import ChangeValue from './change-value.vue';

const {
    change,
    isOld = false,
    struck = false,
} = defineProps<{ change: ActivityChange; isOld?: boolean; struck?: boolean }>();
</script>

<template>
    <del
        v-if="isOld"
        :class="cn('min-w-0 text-muted-foreground', struck ? 'decoration-muted-foreground/60' : 'no-underline')"
        ><ChangeValue :change="change" :value="change.old"
    /></del>
    <ins v-else class="min-w-0 no-underline"><ChangeValue :change="change" :value="change.new" /></ins>
</template>
