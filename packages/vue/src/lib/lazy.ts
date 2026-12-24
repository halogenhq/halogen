import { onRetry, PartLoadError } from '@halogenhq/core';
import { defineAsyncComponent, defineComponent, h, shallowRef, type Component } from 'vue';

// The component that `load`'s module exports by default, loaded on first use, under a `PartSuspense`. The `import()`
// stays at the call, where the bundler reads it. The server waits for its code, and the browser hydrates what it drew.
export function lazyPart<Part extends Component>(load: () => Promise<{ default: Part }>): Part {
    const start = () =>
        defineAsyncComponent(() =>
            loadShown(load).then(
                (module) => module.default,
                (cause: unknown) => {
                    onRetry(() => (part.value = start()));
                    throw new PartLoadError('A part failed to load', { cause });
                },
            ),
        );
    const part = shallowRef<Component>(start());
    return defineComponent({
        name: 'LazyPart',
        inheritAttrs: false,
        setup:
            (_, { attrs, slots }) =>
            () =>
                h(part.value, attrs, slots),
    }) as unknown as Part;
}

const LEAVING_MS = 10_000;

// WebKit cancels the imports of a page that the user leaves, which shows until the next one answers. Its part didn't
// fail, so it keeps waiting. A page that stays after all, as a download's does, tells of the failure late.
async function loadShown<M>(load: () => Promise<M>): Promise<M> {
    if (import.meta.env.SSR) return load();
    let isLeaving = false;
    const leave = () => (isLeaving = true);
    // Only while the code loads, as a page that listens to it for good may miss the browser's back cache.
    window.addEventListener('beforeunload', leave);
    try {
        return await load();
    } catch (error) {
        if (isLeaving) await new Promise((resolve) => setTimeout(resolve, LEAVING_MS));
        throw error;
    } finally {
        window.removeEventListener('beforeunload', leave);
    }
}
