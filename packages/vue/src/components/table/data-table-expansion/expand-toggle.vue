<script setup lang="ts">
import { ChevronRightIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

defineProps<{
    expanded: boolean;
    controls: string;
    title: string;
    // A card's first line, which the toggle keeps to, as the card's actions beside it do.
    inline?: boolean;
}>();
defineEmits<{ toggle: [] }>();
const t = useTranslator();
</script>

<template>
    <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        :class="cn(inline && 'size-6')"
        :aria-expanded="expanded"
        :aria-controls="controls"
        :aria-label="t(expanded ? 'table.expand.hide' : 'table.expand.show', { title })"
        @click="$emit('toggle')"
    >
        <ChevronRightIcon
            aria-hidden="true"
            :class="cn('transition-transform duration-100', expanded ? 'rotate-90' : 'rtl:rotate-180')"
        />
    </Button>
</template>
