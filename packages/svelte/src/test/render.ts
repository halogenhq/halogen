import { render as mount, cleanup } from '@testing-library/svelte';
import type { Component, ComponentProps, Snippet } from 'svelte';
import { afterEach } from 'vitest';
import { providePanel } from '@/lib/panel-context.svelte';
import Drawn from '@/test/drawn.svelte';
import Run from '@/test/run.svelte';

afterEach(() => cleanup());

// Mounts the component with the panel's context, as the panel's own app does.
export function render<C extends Component<any>>(component: C, props?: ComponentProps<C>, target?: HTMLElement) {
    return mount(component as Component<any>, { props, target, context: providePanel() });
}

// Runs a rune module's function alone, in a component of its own.
export function run<Result>(use: () => Result) {
    let result!: Result;
    const { unmount } = render(Run, { use: () => void (result = use()) });
    return { result, unmount };
}

// Mounts a snippet that a test's component exports, and draws it again with what `redraw` gives it.
export function draw<Given>(snippet: Snippet<[Given]>, given: NoInfer<Given>) {
    const { rerender, ...drawn } = render(Drawn as Component<any>, { snippet, given });
    return { ...drawn, redraw: (next: NoInfer<Given>) => rerender({ given: next }) };
}
