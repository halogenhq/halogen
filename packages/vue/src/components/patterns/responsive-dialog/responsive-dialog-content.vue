<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import DialogContent from '@/components/patterns/dialog.vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <DialogContent :class="cn('responsive-dialog', className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DialogContent>
</template>
