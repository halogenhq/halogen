<script setup lang="ts">
import { OTPInput } from '@ui-sdk/vue/otp-input';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { containerClass, class: className } = defineProps<{
    containerClass?: HTMLAttributes['class'];
    class?: HTMLAttributes['class'];
}>();

const classes =
    'flex items-center gap-2 has-disabled:opacity-50 data-disabled:cursor-not-allowed data-disabled:opacity-50';
</script>

<template>
    <OTPInput :class="cn(classes, containerClass, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </OTPInput>
</template>
