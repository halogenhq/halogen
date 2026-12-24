import { untrack } from 'svelte';

type Session<Options> = {
    setOptions: (options: Options) => void;
    start?: () => () => void;
};

// One of core's sessions for the component's life, which takes the options as they change, and starts once the component
// has mounted.
export function useSession<Options, S extends Session<Options>>(
    create: (options: Options) => S,
    options: () => Options,
): S {
    const session = untrack(() => create(options()));
    $effect.pre(() => {
        const next = options();
        untrack(() => session.setOptions(next));
    });
    $effect(() => untrack(() => session.start?.()));
    return session;
}
