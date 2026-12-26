<script setup lang="ts">
import type { HiddenResource } from '@halogenhq/core';
import { denialParts } from '@halogenhq/core/error-page';
import { EyeOffIcon } from '@lucide/vue';
import ErrorText from '@/components/error-text.vue';
import { Item, ItemContent, ItemMedia } from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';

defineProps<{ resources: HiddenResource[] }>();
const t = useTranslator();
</script>

<template>
    <Item variant="outline" class="flex-nowrap items-start bg-card px-4">
        <ItemMedia variant="icon" class="h-lh text-muted-foreground"><EyeOffIcon aria-hidden="true" /></ItemMedia>
        <ItemContent role="list" class="min-w-0">
            <p v-for="(resource, index) in resources" :key="index" role="listitem" class="wrap-anywhere">
                <ErrorText :parts="denialParts(t, resource)" />
            </p>
        </ItemContent>
    </Item>
</template>
