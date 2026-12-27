import { vi } from 'vitest';

// What jsdom lacks and a browser has.
vi.stubGlobal(
    'ResizeObserver',
    class {
        observe() {}
        disconnect() {}
    },
);
// Each map waits for its turn on the screen, which `scrollToMaps()` gives them all.
const waiting = new Set<() => void>();
vi.stubGlobal(
    'IntersectionObserver',
    class {
        #show: () => void;
        constructor(callback: (entries: { isIntersecting: boolean }[]) => void) {
            this.#show = () => callback([{ isIntersecting: true }]);
        }
        observe() {
            waiting.add(this.#show);
        }
        disconnect() {
            waiting.delete(this.#show);
        }
    },
);
export const scrollToMaps = () => [...waiting].forEach((show) => show());
vi.stubGlobal('matchMedia', () => ({ matches: false }));

const labels = {
    map: 'Map',
    zoomIn: 'Zoom in',
    zoomOut: 'Zoom out',
    failed: "The map can't load.",
};

const tiles = {
    url: 'https://tiles.example.com/{z}/{x}/{y}.png',
    attribution: '<a href="https://example.com">Example</a>',
};

export const entryProps = {
    link: 'https://maps.example.com/?q={lat},{lng}&at={lat}',
    none: 'No location',
    map: { tiles, center: null, zoom: 13, labels },
};

export const pickerProps = {
    label: 'Location',
    latitude: 'latitude',
    longitude: 'longitude',
    map: {
        tiles,
        center: null,
        zoom: 13,
        labels: {
            ...labels,
            pick: 'Map: click to place the pin',
            keys: 'Enter places the pin in the middle.',
        },
    },
};

export function layout(input: Record<string, unknown> = {}) {
    const child = (name: string) => ({ component: 'TextInput', name, label: name, type: 'number', ...input });
    return {
        component: 'MapsPicker',
        custom: 'layout',
        props: pickerProps,
        children: [child('latitude'), child('longitude')],
    } as never;
}

export function hostForm(values: Record<string, unknown>, operation = 'edit') {
    const listeners = new Set<() => void>();
    return {
        operation,
        get: (name: string) => values[name],
        set: (name: string, value: unknown) => {
            values[name] = value;
            for (const listener of listeners) listener();
        },
        subscribe: (listener: () => void) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => values,
        listeners,
    };
}
