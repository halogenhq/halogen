<script setup lang="ts">
import { AlertDialogDescription as AlertDialogDescriptionPrimitive } from '@ui-sdk/vue/alert-dialog';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'text-sm text-balance text-muted-foreground md:text-pretty *:[a]:underline *:[a]:underline-offset-3 *:[a]:hover:text-foreground';
</script>

<template>
    <AlertDialogDescriptionPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </AlertDialogDescriptionPrimitive>
</template>
