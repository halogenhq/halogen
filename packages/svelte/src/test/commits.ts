import type { Component } from 'svelte';
import Counted from './counted.svelte';

const commits: string[] = [];

// `Part`, which adds its name to the commits as it draws and as what it is given changes. A test mocks the part's
// module with it.
export function counted<P extends object>(Part: Component<any>, nameOf: (props: P) => string): Component<any> {
    const commit = (props: P) => void commits.push(nameOf(props));
    const drawn = (internals: unknown, props: object) =>
        (Counted as unknown as (internals: unknown, props: object) => object)(internals, { Part, commit, props });
    return drawn as unknown as Component<any>;
}

// The parts that drew since it was last asked, each once.
export function takeCommits() {
    return [...new Set(commits.splice(0))].sort();
}
