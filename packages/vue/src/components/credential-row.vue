<script setup lang="ts">
import { Button } from '@/components/patterns/button';
import { Badge } from '@/components/ui/badge';

// A passkey, a token or a client that the user may take back, whose button names it.
const { title, badge, lines, action } = defineProps<{
    title: string;
    badge?: string;
    lines: string[];
    action: string;
}>();
const emit = defineEmits<{ action: [] }>();
defineSlots<{ icon?: () => unknown }>();
</script>

<template>
    <li class="flex items-start gap-3">
        <span v-if="$slots.icon" class="mt-0.5 text-muted-foreground" aria-hidden="true"><slot name="icon" /></span>
        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
            <div class="flex flex-wrap items-center gap-2">
                <span class="min-w-0 text-sm font-medium wrap-anywhere">{{ title }}</span>
                <Badge
                    v-if="badge"
                    variant="outline"
                    class="h-auto min-h-5 shrink text-start wrap-anywhere whitespace-normal"
                    >{{ badge }}</Badge
                >
            </div>
            <span v-for="line in lines" :key="line" class="text-sm text-muted-foreground">{{ line }}</span>
        </div>
        <Button variant="ghost" :aria-label="`${action} ${title}`" @click="emit('action')">{{ action }}</Button>
    </li>
</template>
