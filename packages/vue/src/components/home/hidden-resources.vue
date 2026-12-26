<script setup lang="ts">
import { hiddenResourceText, type HiddenResource } from '@halogenhq/core';
import { EyeOffIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Item, ItemContent, ItemMedia } from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';

const { resources } = defineProps<{ resources: HiddenResource[] }>();
const t = useTranslator();
const lines = computed(() =>
    resources.map((resource) => ({ method: resource.policyMethod, text: hiddenResourceText(t, resource) })),
);
</script>

<template>
    <Item variant="outline" class="flex-nowrap items-start bg-card px-4">
        <ItemMedia variant="icon" class="h-lh text-muted-foreground"><EyeOffIcon aria-hidden="true" /></ItemMedia>
        <ItemContent role="list" class="min-w-0">
            <p v-for="({ method, text }, index) in lines" :key="index" role="listitem" class="wrap-anywhere">
                {{ text[0] }}<code class="font-mono">{{ method }}</code>{{ text[1] }}
            </p>
        </ItemContent>
    </Item>
</template>
