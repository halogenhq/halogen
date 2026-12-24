<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const PeekCard = lazyPart(() => import('@/components/peek-card.vue'));

// As long as a tooltip's delay, in milliseconds.
const DELAY = 600;

// The line is the trigger's own, since a value's inner box takes no underline or cuts it. On a card, its hit area stays
// over that of a tooltip on the next line.
const LINE =
    'relative hit-area min-h-6 pointer-coarse:z-1 w-fit max-w-full min-w-0 cursor-default rounded-sm text-start before:absolute before:inset-x-0 before:bottom-0.5 before:border-b before:border-dotted before:border-muted-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
</script>

<script setup lang="ts">
import { isSafeUrl } from '@halogenhq/core';
import { PanelRightOpenIcon } from '@lucide/vue';
import { computed, onBeforeUnmount, ref, type HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import PartSuspense from '@/components/suspense.vue';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import PeekLoading from './peek-loading.vue';

// A card of the related record beside the slot, its value, which the pointer, the focus or a press opens.
const {
    url,
    label,
    beside,
    class: className,
} = defineProps<{
    // What answers the related record's entries, as the server gave it.
    url?: string | null;
    // The column's or the entry's label.
    label: string;
    // Whether the value holds a control of its own, such as a link, so that a button after it opens the card.
    beside: boolean;
    class?: HTMLAttributes['class'];
}>();
const t = useTranslator();
const open = ref(false);
const address = computed(() => (url && isSafeUrl(url) ? url : undefined));
const name = computed(() => t('peek.open', { label }));

let timer: ReturnType<typeof setTimeout> | undefined;
onBeforeUnmount(() => clearTimeout(timer));
// The focus that comes back to the trigger as its card closes opens no other.
let rests = false;

function change(next: boolean) {
    clearTimeout(timer);
    rests = !next;
    open.value = next;
}
function focus(event: FocusEvent) {
    if (rests || !(event.currentTarget as HTMLElement).matches(':focus-visible')) return;
    timer = setTimeout(() => (open.value = true), DELAY);
}
function blur() {
    clearTimeout(timer);
    rests = false;
}
</script>

<template>
    <slot v-if="!address" />
    <Popover v-else :open="open" open-on-hover :delay="DELAY" @update:open="change">
        <span v-if="beside" class="inline-flex max-w-full min-w-0 items-center gap-1">
            <slot />
            <PopoverTrigger :aria-label="name" @focus="focus" @blur="blur">
                <template #render="{ props, children }">
                    <Button variant="ghost" size="icon-xs" class="shrink-0 text-muted-foreground" v-bind="props">
                        <component :is="children" />
                    </Button>
                </template>
                <PanelRightOpenIcon aria-hidden="true" class="rtl:-scale-x-100" />
            </PopoverTrigger>
        </span>
        <PopoverTrigger v-else :class="cn(LINE, className)" @focus="focus" @blur="blur"><slot /></PopoverTrigger>
        <PopoverContent
            :aria-label="name"
            align="start"
            initial-focus="none"
            class="@container w-80 max-w-[calc(100vw-2rem)] p-4"
        >
            <PartSuspense>
                <PeekCard :url="address" />
                <template #fallback><PeekLoading /></template>
            </PartSuspense>
        </PopoverContent>
    </Popover>
</template>
