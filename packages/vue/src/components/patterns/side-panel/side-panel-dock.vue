<script setup lang="ts">
import { readJson, userStorageKey, writeJson } from '@halogenhq/core';
import { DialogContent } from '@ui-sdk/vue/dialog';
import { computed, inject, ref, useId, watchPostEffect } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { Sheet, SheetContent } from '@/components/ui/sheet';
import { useDirection } from '@/lib/i18n';
import { lazyPart } from '@/lib/lazy';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useCloseOnVisit } from '@/lib/use-close-on-visit';
import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom';
import { useShellSidebar } from '@/lib/use-shell-sidebar';
import { SIDE_PANEL } from './context';
import SidePanelContent from './side-panel-content.vue';

// Where the side panel docks beside the default slot, the page.

// The handle that sizes a docked panel comes with the first panel that opens.
const SidePanelHandle = lazyPart(() => import('@/components/patterns/side-panel-handle.vue'));

// In pixels, until the user drags the panel to another width, which the browser keeps.
const WIDTH = 400;

const place = inject(SIDE_PANEL)!;
const { opened, panel } = place;
const { overPage } = useShellSidebar();
const isOpen = computed(() => opened.value !== null);
const close = () => void (opened.value = null);

const auth = useAuth();
const settings = usePanel();
const widthKey = computed(() =>
    userStorageKey('side-panel-width', { auth: auth.value, panel: settings.value }, settings.value.path),
);
const width = ref(readJson<number>(widthKey.value) ?? WIDTH);
const panelId = useId();
const titleId = useId();

const phone = useIsBelow('sm');
useCoversWindowBottom(() => overPage.value && isOpen.value);
useCloseOnVisit(
    () => overPage.value && isOpen.value,
    () => {
        if (!place.isHeld) close();
    },
);

// The focus goes to the panel as one opens, so that a screen reader reads where it is, and back to what opened it as it
// closes, when the focus was in it.
const openedId = computed(() => opened.value?.id);
watchPostEffect((onCleanup) => {
    if (!openedId.value) return;
    const opener = document.activeElement as HTMLElement | null;
    const region = document.querySelector<HTMLElement>('[data-side-panel-title]');
    region?.focus();
    const around = region?.closest('section, [data-halogen-sheet]');
    onCleanup(() => {
        const focused = document.activeElement;
        if (focused === document.body || (focused && around?.contains(focused)) || !focused?.isConnected)
            opener?.focus();
    });
});

// A toast at the window's end sits beside the panel rather than over its composer: `toast.css` moves the toasts' region
// by the room that the panel takes from that edge (`--side-panel-inset`). A phone's sheet takes the whole window, so its
// toasts drop from the top instead.
const direction = useDirection();
watchPostEffect((onCleanup) => {
    const element = panel.value;
    if (!element || (overPage.value && phone.value)) return;
    const rtl = direction.value === 'rtl';
    const root = document.documentElement;
    const measure = () => {
        const { left, right } = element.getBoundingClientRect();
        root.style.setProperty('--side-panel-inset', `${Math.max(0, rtl ? right : root.clientWidth - left)}px`);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    observer.observe(root);
    onCleanup(() => {
        observer.disconnect();
        root.style.removeProperty('--side-panel-inset');
    });
});
</script>

<template>
    <div class="flex min-w-0 flex-1">
        <!-- The page's column cuts what bleeds out of it, as the action bar's backdrop, at the docked panel. -->
        <div class="flex min-w-0 flex-1 flex-col overflow-x-clip"><slot /></div>
        <section
            v-if="!overPage && isOpen"
            :id="panelId"
            :aria-labelledby="titleId"
            :style="{ width: `${width}px`, blockSize: 'calc(100svh - var(--header-height))' }"
            class="sticky top-(--header-height) flex max-w-1/2 shrink-0 flex-col self-start border-s bg-card text-sm text-card-foreground print:hidden"
        >
            <PartSuspense>
                <SidePanelHandle
                    v-model:width="width"
                    :panel="panelId"
                    @width-commit="(next) => writeJson(widthKey, next)"
                />
            </PartSuspense>
            <SidePanelContent :title-id="titleId" />
        </section>
    </div>
    <Sheet
        v-if="overPage && isOpen"
        open
        :modal="phone"
        :close-on-outside-press="false"
        @update:open="(next: boolean) => !next && close()"
    >
        <SheetContent
            v-if="phone && opened?.isSheet"
            side="bottom"
            :show-close-button="false"
            initial-focus="[data-side-panel-title]"
            data-halogen-sheet=""
            class="top-12 gap-0 rounded-t-xl bg-card safe-area-pad pt-0 text-card-foreground data-[side=bottom]:bottom-(--keyboard-inset)"
        >
            <SidePanelContent :title-id="titleId" is-dialog />
        </SheetContent>
        <!--
            The registry's SheetContent always draws a backdrop, which would cover the page that a non-modal sheet leaves
            usable, so the sheet's content is UI SDK's, without one.
        -->
        <DialogContent
            v-else
            initial-focus="[data-side-panel-title]"
            data-halogen-sheet=""
            :style="{ '--side-panel-width': `${width}px` }"
            class="fixed inset-0 bottom-(--keyboard-inset) flex flex-col bg-card safe-area-pad text-sm text-card-foreground shadow-lg sm:start-auto sm:w-(--side-panel-width) sm:max-w-1/2 sm:border-s sm:ps-0"
        >
            <SidePanelContent :title-id="titleId" is-dialog />
        </DialogContent>
    </Sheet>
</template>
