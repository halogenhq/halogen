<script lang="ts">
// The room that a popup has under what opens it, past which it scrolls, and the space under a shorter one.
const POPUP_ROOM = 304;
const POPUP_MARGIN = 24;
// What a popup as tall as the window gets, such as a slide-over: one that followed it would grow for ever.
const WINDOW_TALL = 480;
// How long the page that embeds the frame has to give it the height that it asks for.
const FRAME_WAIT = 400;
const PRESS_WAIT = 500;
const CONTROL_WAIT = 5000;

const POPUP = ['listbox', 'menu', 'dialog', 'alertdialog'].map((role) => `[role="${role}"]`).join();
const BUTTON = 'button, [role="button"], [role="menuitem"], [role="tab"]';

function shownPopup() {
    const last = [...document.querySelectorAll<HTMLElement>(POPUP)].at(-1);
    return last?.childElementCount ? last : undefined;
}

function enabledButton(name: string) {
    return [...document.querySelectorAll<HTMLElement>(BUTTON)].find(
        (button) =>
            button.checkVisibility() &&
            !button.matches(':disabled, [aria-disabled="true"]') &&
            (button.getAttribute('aria-label') ?? button.textContent?.trim()) === name,
    );
}

// Its foot from the document's top, by its offsets, as its box grows while it enters. A menu inside another counts from
// it.
function footOf(popup: HTMLElement) {
    let foot = popup.offsetHeight;
    for (let box: Element | null = popup; box instanceof HTMLElement; box = box.offsetParent) foot += box.offsetTop;
    return foot;
}
</script>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import Loading from '@/components/loading.vue';

// Opens the field's list as the keyboard does, or presses the named buttons in order, each once it has drawn. The box
// reserves room under its content first, and again under a button inside a popup, as a popup without room under its
// control opens above it. It then fits the popups, which sit over the page rather than in its flow. The scene counts as
// loading until then.
const { field, press = [] } = defineProps<{ field?: string; press?: string[] }>();
const box = useTemplateRef('box');
const height = ref(0);
const reserved = ref(0);
const isOpened = ref(false);
const style = computed(() => ({
    minHeight: `${isOpened.value ? height.value : reserved.value}px`,
    paddingBottom: isOpened.value ? undefined : `${POPUP_ROOM}px`,
}));
const heightTo = (foot: number) => foot - box.value!.getBoundingClientRect().top;

const names = [...press];
// From the moment that a button is found until its press has drawn what it opens. A popup that stands meanwhile is an
// earlier press's.
let isPressing = false;
let control: HTMLElement | undefined;
let popup: HTMLElement | undefined;

const resizes = new ResizeObserver(() => {
    if (!control || !popup) return;
    if (popup.offsetHeight >= innerHeight) {
        height.value = WINDOW_TALL;
        isOpened.value = true;
        return;
    }
    const bottom = footOf(popup) + POPUP_MARGIN;
    const room = popup.ariaModal === 'true' ? bottom : control.getBoundingClientRect().bottom + POPUP_ROOM;
    // A shorter frame shortens a long popup, so the box never shrinks.
    height.value = Math.max(height.value, heightTo(Math.min(bottom, room)));
    isOpened.value = true;
});

function pressNext(button: HTMLElement) {
    const name = names.shift()!;
    control = button;
    isPressing = true;
    const isInside = button.closest(POPUP) !== null;
    const wait = isInside ? FRAME_WAIT : 0;
    if (isInside) reserved.value = heightTo(button.getBoundingClientRect().bottom + POPUP_ROOM);
    setTimeout(() => button.click(), wait);
    setTimeout(() => {
        if (!box.value) return;
        isPressing = false;
        // A table draws its rows again once it knows its width, which drops the button that was pressed.
        if (!button.isConnected && !shownPopup()) names.unshift(name);
        const isLast = !names.length;
        look();
        // A press that opens nothing, as one that adds an item.
        if (isLast && !popup) isOpened.value = true;
    }, PRESS_WAIT + wait);
}

function look() {
    if (isPressing) return;
    if (field && !control) {
        control = box.value!.querySelector<HTMLElement>(`#${CSS.escape(field)}:not(:disabled)`) ?? undefined;
        control?.focus({ preventScroll: true });
        control?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }));
    }
    const button = names.length ? enabledButton(names[0]) : undefined;
    if (button) return pressNext(button);
    if (popup?.isConnected || names.length || !control) return;
    const last = shownPopup();
    if (!last) return;
    popup = last.closest<HTMLElement>('[data-slot$="-content"]') ?? last;
    resizes.observe(popup);
}

const changes = new MutationObserver(look);
let waiting: ReturnType<typeof setTimeout> | undefined;
let missing: ReturnType<typeof setTimeout> | undefined;
function begin() {
    clearTimeout(waiting);
    removeEventListener('resize', grown);
    changes.observe(document.body, { attributeFilter: ['disabled'], childList: true, subtree: true });
    look();
    // A narrow page may not have the control, as a phone's list keeps its views under Display.
    missing = setTimeout(() => (isOpened.value ||= !control), CONTROL_WAIT);
}
function grown() {
    if (innerHeight >= document.documentElement.getBoundingClientRect().height) begin();
}
onMounted(() => {
    waiting = setTimeout(begin, FRAME_WAIT);
    addEventListener('resize', grown);
});
onBeforeUnmount(() => {
    clearTimeout(waiting);
    clearTimeout(missing);
    removeEventListener('resize', grown);
    changes.disconnect();
    resizes.disconnect();
});
</script>

<template>
    <div ref="box" :style="style">
        <slot />
        <Loading v-if="!isOpened" />
    </div>
</template>
