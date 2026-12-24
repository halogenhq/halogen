<script module lang="ts">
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

    // Its parts' texts run together or stand apart, as their markup has it.
    const withoutSpaces = (text: string) => text.replace(/\s+/g, '');

    function enabledButton(name: string) {
        return [...document.querySelectorAll<HTMLElement>(BUTTON)].find(
            (button) =>
                button.checkVisibility() &&
                !button.matches(':disabled, [aria-disabled="true"]') &&
                withoutSpaces(button.getAttribute('aria-label') ?? button.textContent ?? '') === withoutSpaces(name),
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

<script lang="ts">
    import { onMount, type Snippet } from 'svelte';
    import Loading from '@/components/loading.svelte';

    // Opens the field's list as the keyboard does, or presses the named buttons in order, each once it has drawn. The box
    // reserves room under its content first, and again under a button inside a popup, as a popup without room under its
    // control opens above it. It then fits the popups, which sit over the page rather than in its flow. The scene counts as
    // loading until then.
    let { field, press = [], children }: { field?: string; press?: string[]; children: Snippet } = $props();
    let box: HTMLElement;
    let height = $state(0);
    let reserved = $state(0);
    let isOpened = $state(false);
    const heightTo = (foot: number) => foot - box.getBoundingClientRect().top;

    function open() {
        const names = [...press];
        let isShown = true;
        // From the moment that a button is found until its press has drawn what it opens. A popup that stands meanwhile is an
        // earlier press's.
        let isPressing = false;
        let control: HTMLElement | undefined;
        let popup: HTMLElement | undefined;

        const resizes = new ResizeObserver(() => {
            if (!control || !popup) return;
            if (popup.offsetHeight >= innerHeight) {
                height = WINDOW_TALL;
                isOpened = true;
                return;
            }
            const bottom = footOf(popup) + POPUP_MARGIN;
            const room = popup.ariaModal === 'true' ? bottom : control.getBoundingClientRect().bottom + POPUP_ROOM;
            // A shorter frame shortens a long popup, so the box never shrinks.
            height = Math.max(height, heightTo(Math.min(bottom, room)));
            isOpened = true;
        });

        function pressNext(button: HTMLElement) {
            const name = names.shift()!;
            control = button;
            isPressing = true;
            const isInside = button.closest(POPUP) !== null;
            const wait = isInside ? FRAME_WAIT : 0;
            if (isInside) reserved = heightTo(button.getBoundingClientRect().bottom + POPUP_ROOM);
            setTimeout(() => button.click(), wait);
            setTimeout(() => {
                if (!isShown) return;
                isPressing = false;
                // A table draws its rows again once it knows its width, which drops the button that was pressed.
                if (!button.isConnected && !shownPopup()) names.unshift(name);
                const isLast = names.length === 0;
                look();
                // A press that opens nothing, as one that adds an item.
                if (isLast && !popup) isOpened = true;
            }, PRESS_WAIT + wait);
        }

        function look() {
            if (isPressing) return;
            if (field && !control) {
                control = box.querySelector<HTMLElement>(`#${CSS.escape(field)}:not(:disabled)`) ?? undefined;
                control?.focus({ preventScroll: true });
                control?.dispatchEvent(
                    new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }),
                );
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
        let missing: ReturnType<typeof setTimeout> | undefined;
        function begin() {
            clearTimeout(waiting);
            removeEventListener('resize', grown);
            changes.observe(document.body, { attributeFilter: ['disabled'], childList: true, subtree: true });
            look();
            // A narrow page may not have the control, as a phone's list keeps its views under Display.
            missing = setTimeout(() => {
                if (!control) isOpened = true;
            }, CONTROL_WAIT);
        }
        function grown() {
            if (innerHeight >= document.documentElement.getBoundingClientRect().height) begin();
        }
        const waiting = setTimeout(begin, FRAME_WAIT);
        addEventListener('resize', grown);

        return () => {
            isShown = false;
            clearTimeout(waiting);
            clearTimeout(missing);
            removeEventListener('resize', grown);
            changes.disconnect();
            resizes.disconnect();
        };
    }
    onMount(open);
</script>

<div
    bind:this={box}
    style:min-height={`${isOpened ? height : reserved}px`}
    style:padding-bottom={isOpened ? undefined : `${POPUP_ROOM}px`}
>
    {@render children()}
    {#if !isOpened}<Loading />{/if}
</div>
