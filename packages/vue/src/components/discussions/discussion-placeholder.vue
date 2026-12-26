<script setup lang="ts">
import { MessageCircleIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// The `DiscussionButton` until its code has loaded, as wide, so that the page's heading keeps its room.
const t = useTranslator();
</script>

<template>
    <Button variant="outline" size="lg" class="max-sm:min-w-9" disabled>
        <MessageCircleIcon aria-hidden="true" /><span class="max-sm:sr-only">{{ t('discussions.button') }}</span>
    </Button>
</template>
