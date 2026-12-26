<script setup lang="ts">
import { CopyIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { ItemActions } from '@/components/ui/item';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

const { text } = defineProps<{ text: string }>();
const t = useTranslator();
</script>

<template>
    <ItemActions>
        <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            class="text-muted-foreground"
            :aria-label="t('table.copy', { label: text })"
            @click="() => void copyText(text, t)"
        >
            <CopyIcon aria-hidden="true" />
        </Button>
    </ItemActions>
</template>
