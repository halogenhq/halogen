import { render as mount, cleanup } from '@testing-library/svelte';
import type { Component, ComponentProps } from 'svelte';
import { afterEach } from 'vitest';
import { providePanel } from '@/lib/panel-context.svelte';
import Run from '@/test/run.svelte';

afterEach(() => cleanup());

// Mounts the component with the panel's context, as the panel's own app does.
export function render<C extends Component<any>>(component: C, props?: ComponentProps<C>) {
    return mount(component as Component<any>, { props, context: providePanel() });
}

// Runs a rune module's function alone, in a component of its own.
export function run<Result>(use: () => Result) {
    let result!: Result;
    const { unmount } = render(Run, { use: () => void (result = use()) });
    return { result, unmount };
}
