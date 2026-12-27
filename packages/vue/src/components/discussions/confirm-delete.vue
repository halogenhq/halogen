<script setup lang="ts">
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// Asks in the place of a message's actions.
const emit = defineEmits<{ delete: []; cancel: [] }>();
const t = useTranslator();
</script>

<template>
    <span class="self-center text-xs text-muted-foreground">{{ t('discussions.delete_confirm') }}</span>
    <Button variant="destructive" size="xs" @click="() => emit('delete')">
        {{ t('discussions.delete') }}
    </Button>
    <Button variant="ghost" size="xs" @click="() => emit('cancel')">
        {{ t('discussions.composer.cancel') }}
    </Button>
</template>
