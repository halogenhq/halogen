<script setup lang="ts">
import { OTPInputGroup as OTPInputGroupPrimitive } from '@ui-sdk/vue/otp-input';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes =
    'flex items-center rounded-lg has-aria-invalid:border-destructive has-aria-invalid:ring-3 has-aria-invalid:ring-destructive/20 dark:has-aria-invalid:ring-destructive/40';
</script>

<template>
    <OTPInputGroupPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </OTPInputGroupPrimitive>
</template>
