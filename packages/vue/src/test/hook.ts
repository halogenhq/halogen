import { nextTick, shallowRef } from 'vue';
import { run } from '@/test/render';

// Runs a composable whose argument `rerender` replaces.
export function withArgument<Argument, Result>(use: (argument: () => Argument) => Result, initial: Argument) {
    const argument = shallowRef(initial);
    return {
        ...run(() => use(() => argument.value)),
        rerender: (next: Argument) => {
            argument.value = next;
            return nextTick();
        },
    };
}
