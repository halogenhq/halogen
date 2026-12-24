<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { InputGroupButton } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A plain select and a tree have button triggers, so the clear must be a sibling of the trigger.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const t = useTranslator();
</script>

<template>
    <InputGroupButton
        size="icon-xs"
        :aria-label="t('actions.clear')"
        :class="cn('absolute end-9 top-1/2 -translate-y-1/2 text-muted-foreground', className)"
    >
        <XIcon aria-hidden="true" />
    </InputGroupButton>
</template>
