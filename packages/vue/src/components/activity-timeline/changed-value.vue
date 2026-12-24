<script setup lang="ts">
import type { ActivityChange } from '@halogenhq/core';
import ChangeValue from './change-value.vue';

const { change, isOld = false } = defineProps<{ change: ActivityChange; isOld?: boolean }>();
</script>

<template>
    <del v-if="isOld" class="min-w-0 text-muted-foreground decoration-muted-foreground/60"
        ><ChangeValue :change="change" :value="change.old"
    /></del>
    <ins v-else class="min-w-0 no-underline"><ChangeValue :change="change" :value="change.new" /></ins>
</template>
