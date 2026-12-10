// @vitest-environment jsdom
import { act, render } from '@testing-library/react';
import { lazy } from 'react';
import { expect, it } from 'vitest';
import { Suspense, whenLoaded } from './suspense';

it('counts a boundary that shows its fallback as loading until its content shows', async () => {
    type Module = { default: () => string };
    let load: (module: Module) => void = () => {};
    const Field = lazy(() => new Promise<Module>((resolve) => (load = resolve)));
    expect(whenLoaded()).toBeUndefined();
    render(
        <Suspense fallback="…">
            <Field />
        </Suspense>,
    );
    const loaded = whenLoaded();
    expect(loaded).toBeInstanceOf(Promise);
    await act(async () => load({ default: () => 'Name' }));
    await loaded;
    expect(document.body.textContent).toBe('Name');
    expect(whenLoaded()).toBeUndefined();
});
