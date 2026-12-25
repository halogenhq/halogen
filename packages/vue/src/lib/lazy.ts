import { loadShown, onRetry, PartLoadError } from '@halogenhq/core';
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
