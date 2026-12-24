<script setup lang="ts">
import { Dialog } from '@/components/ui/dialog';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom';

// Decided each time it opens: a dialog centred in the window from `sm` up, and a bottom sheet below it.
const { open = undefined } = defineProps<{ open?: boolean }>();
// Vue keeps the listener of a declared prop's model from falling through to the dialog.
const emit = defineEmits<{ 'update:open': [open: boolean] }>();
const sheet = useIsBelow('sm');
useCoversWindowBottom(() => sheet.value && open === true);
</script>

<template>
    <Dialog
        :open="open"
        :presentation="sheet ? 'sheet' : 'dialog'"
        @update:open="(next: boolean) => emit('update:open', next)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </Dialog>
</template>
