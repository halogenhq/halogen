<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// What the Display button opens, the layout, the sort, the group and the columns, loads as it first opens.
const DataTableDisplay = lazyPart(() => import('@/components/table/data-table-display/data-table-display.vue'));
</script>

<script setup lang="ts">
import { Settings2Icon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import PartSuspense from '@/components/suspense.vue';
import type { DisplayProps } from '@/components/table/data-table-display';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { class: className } = defineProps<{
    display: DisplayProps;
    // A phone's window shows it as a bottom sheet.
    sheet: boolean;
    class?: HTMLAttributes['class'];
}>();
defineSlots<{ viewsMenu?: () => unknown }>();
const t = useTranslator();
</script>

<template>
    <Popover :presentation="sheet ? 'sheet' : 'popover'">
        <PopoverTrigger>
            <template #render="{ props, children }">
                <Button variant="outline" v-bind="props" :class="cn('@max-md/list:w-8 @max-md/list:px-0', className)">
                    <component :is="children" />
                </Button>
            </template>
            <Settings2Icon aria-hidden="true" />
            <span class="@max-md/list:sr-only">{{ t('table.display') }}</span>
        </PopoverTrigger>
        <PopoverContent align="end" class="responsive-dialog w-96 max-w-(--available-width) p-4">
            <PartSuspense>
                <DataTableDisplay v-bind="display">
                    <template v-if="$slots.viewsMenu" #viewsMenu><slot name="viewsMenu" /></template>
                </DataTableDisplay>
                <template #fallback><Skeleton aria-hidden="true" class="h-32 w-full" /></template>
            </PartSuspense>
        </PopoverContent>
    </Popover>
</template>
