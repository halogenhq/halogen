<script setup lang="ts">
import { PHONE_SHEET } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { AlertDialogContent as RegistryAlertDialogContent } from '@/components/ui/alert-dialog';
import { cn } from '@/lib/cn';

// Centred in the window from `sm` up, and at the bottom of a phone's, as a form's dialog is there.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

// A record's or an item's name breaks in the question and in the answer, rather than widen the dialog.
const CONTENT = 'grid-cols-[minmax(0,1fr)] wrap-break-word *:min-w-0';
</script>

<template>
    <RegistryAlertDialogContent data-halogen-modal="" :class="cn(PHONE_SHEET, CONTENT, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </RegistryAlertDialogContent>
</template>
