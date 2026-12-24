<script module lang="ts">
    // `bottom-4` and `top-4` in the toaster's region.
    const TOAST_INSET = 16;
</script>

<script lang="ts">
    import type { NotificationScene } from '@halogenhq/conformance/scene';
    import Loading from '@/components/loading.svelte';
    import Toaster, { toaster } from '@/components/toaster.svelte';
    import { toast } from '@/lib/toast';

    // Over a box as tall as the toasts' stack, since the toaster's region is fixed to the window, which is the frame, as
    // tall as what it draws. The scene counts as loading until every toast is there, which waits for the code of its
    // icon and actions. The box takes a toast's height from its content, which keeps its size while the toast's box
    // grows as it enters.
    let { scene }: { scene: NotificationScene } = $props();
    let height = $state(0);
    let isAdded = $state(false);

    async function addToasts() {
        await Promise.all(scene.toasts.map((each) => toast({ ...each, duration: 'persistent' })));
        isAdded = true;
    }

    function followStack(stack: HTMLElement) {
        const resizes = new ResizeObserver(() => {
            const shown = [...stack.querySelectorAll<HTMLElement>('[data-slot="toast-content"]')];
            const tallest = Math.max(0, ...shown.map((content) => content.scrollHeight));
            height = tallest && tallest + (shown.length - 1) * 12 + 2 * TOAST_INSET;
        });
        const parts = new MutationObserver(() => {
            for (const part of stack.querySelectorAll('[data-slot="toast-content"] > *')) resizes.observe(part);
        });
        parts.observe(stack, { childList: true, subtree: true });
        return () => {
            parts.disconnect();
            resizes.disconnect();
        };
    }

    $effect(() => {
        void addToasts();
        return () => toaster.dismiss();
    });
</script>

<div {@attach followStack} style:height={`${height}px`}>
    <Toaster />
    {#if !isAdded}<Loading />{/if}
</div>
