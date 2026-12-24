import { createApp, type VNodeChild } from 'vue';
import { afterEach } from 'vitest';
import { providePanel } from '@/lib/panel-context';

let mounted: (() => void)[] = [];

afterEach(() => {
    mounted.forEach((unmount) => unmount());
    mounted = [];
});

// Mounts what `setup` draws in an app that provides the panel, as the panel's own does. Testing Library's `render`
// moves what it mounted out of the app's root, where a `<Suspense>` still waiting would put its content.
export function render(setup: () => () => VNodeChild) {
    const container = document.body.appendChild(document.createElement('div'));
    const app = createApp({ setup });
    providePanel(app);
    app.mount(container);
    let isMounted = true;
    const unmount = () => {
        if (!isMounted) return;
        isMounted = false;
        app.unmount();
        container.remove();
    };
    mounted.push(unmount);
    return { container, unmount };
}

// Runs a composable alone, in a component of its own.
export function run<Result>(use: () => Result) {
    let result!: Result;
    const { unmount } = render(() => {
        result = use();
        return () => null;
    });
    return { result, unmount };
}
