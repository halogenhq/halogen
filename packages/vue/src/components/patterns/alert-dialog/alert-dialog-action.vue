<script setup lang="ts">
import { colorClass } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { Button, type ButtonVariant } from '@/components/patterns/button';
import { cn } from '@/lib/cn';

// An alert dialog's answer as the panel's button. It sits apart from `Button`, whose pages load no dialog. One that
// destroys is filled, as a danger action's is, since it's the dialog's one answer.
const { variant, class: className } = defineProps<{ variant?: ButtonVariant; class?: HTMLAttributes['class'] }>();

const ANSWER = 'h-auto min-h-8 min-w-0 shrink py-1 whitespace-normal';
</script>

<template>
    <Button
        data-slot="alert-dialog-action"
        :variant="variant === 'destructive' ? undefined : variant"
        :class="cn(ANSWER, variant === 'destructive' && colorClass('danger', 'solid'), className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </Button>
</template>
