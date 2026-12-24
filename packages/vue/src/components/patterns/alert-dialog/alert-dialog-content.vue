<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { AlertDialogContent as RegistryAlertDialogContent } from '@/components/ui/alert-dialog';
import { cn } from '@/lib/cn';

// Centred in the window from `sm` up, and at the bottom of a phone's, as a form's dialog is there.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const PHONE_SHEET = [
    'max-sm:inset-x-0 max-sm:top-auto max-sm:bottom-0 max-sm:max-h-[88dvh] max-sm:max-w-none! max-sm:translate-none!',
    'max-sm:overflow-y-auto max-sm:rounded-t-2xl max-sm:rounded-b-none',
    'max-sm:pb-[calc(--spacing(4)+env(safe-area-inset-bottom))]',
    'max-sm:data-closed:slide-out-to-bottom max-sm:data-closed:zoom-out-100',
    'max-sm:data-open:slide-in-from-bottom max-sm:data-open:zoom-in-100',
];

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
