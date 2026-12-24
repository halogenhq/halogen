<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { inject, onUnmounted, useTemplateRef, watchPostEffect } from 'vue';
import { Button } from '@/components/patterns/button';
import { SheetClose, SheetDescription, SheetTitle } from '@/components/ui/sheet';
import { useTranslator } from '@/lib/i18n';
import { SIDE_PANEL } from './context';

// The panel's header, over the place that its owner draws in.
const { titleId, isDialog = false } = defineProps<{ titleId: string; isDialog?: boolean }>();
const t = useTranslator();
const { opened, panel, target, tools } = inject(SIDE_PANEL)!;

const header = useTemplateRef('header');
const ownTools = useTemplateRef('ownTools');
const content = useTemplateRef('content');
let owned: (HTMLElement | null)[] = [];
watchPostEffect(() => {
    const around = header.value?.closest<HTMLElement>('section, [data-halogen-sheet]') ?? null;
    // Read from its own elements alone: an effect that reads the place would take it back from the next panel.
    owned = [around, ownTools.value, content.value];
    [panel.value, tools.value, target.value] = [around, ownTools.value, content.value];
});
// The panel that takes this one's place, as it docks, may have mounted first.
onUnmounted(() => {
    for (const [index, place] of [panel, tools, target].entries()) if (place.value === owned[index]) place.value = null;
});
</script>

<template>
    <template v-if="opened">
        <div ref="header" class="flex min-h-14 items-center gap-2 border-b py-2 ps-4 pe-3">
            <div class="min-w-0 flex-1">
                <component
                    :is="isDialog ? SheetTitle : 'h2'"
                    :id="titleId"
                    :tabindex="-1"
                    data-side-panel-title=""
                    class="text-base font-medium text-foreground outline-none"
                >
                    {{ opened.title }}
                </component>
                <component
                    :is="isDialog ? SheetDescription : 'p'"
                    v-if="opened.description"
                    class="text-sm text-muted-foreground"
                >
                    {{ opened.description }}
                </component>
            </div>
            <div ref="ownTools" class="flex items-center gap-1 empty:hidden" />
            <SheetClose v-if="isDialog" :aria-label="t('layout.close')">
                <template #render="{ props, children }">
                    <Button variant="ghost" size="icon-sm" v-bind="props"><component :is="children" /></Button>
                </template>
                <XIcon aria-hidden="true" />
            </SheetClose>
            <Button v-else variant="ghost" size="icon-sm" :aria-label="t('layout.close')" @click="opened = null">
                <XIcon aria-hidden="true" />
            </Button>
        </div>
        <div ref="content" class="flex min-h-0 flex-1 flex-col" />
    </template>
</template>
