<script setup lang="ts">
import { Dialog } from '@/components/ui/dialog';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom';

// Decided each time it opens: a dialog centred in the window from `sm` up, and a bottom sheet below it.
const { open = undefined } = defineProps<{ open?: boolean }>();
const sheet = useIsBelow('sm');
useCoversWindowBottom(() => sheet.value && open === true);
</script>

<template>
    <Dialog :open="open" :presentation="sheet ? 'sheet' : 'dialog'">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </Dialog>
</template>
