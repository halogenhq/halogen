<script setup lang="ts">
import { InfiniteScroll } from '@inertiajs/vue3';
import { useTranslator } from '@/lib/i18n';

// Leaves the list's address as it is.
const { props } = defineProps<{
    // Each next page joins them to those above it, and its reload asks for them beside the records.
    props: string[];
}>();
const t = useTranslator();
</script>

<template>
    <!-- One child of the page, whose gaps the component's markers beside the records would each take. -->
    <div>
        <InfiniteScroll data="records" only-next preserve-url :params="{ only: props }" class="flex flex-col gap-6">
            <slot />
            <template #loading>
                <p role="status" class="py-3 text-center text-sm text-muted-foreground">
                    {{ t('table.pagination.loading') }}
                </p>
            </template>
        </InfiniteScroll>
    </div>
</template>
