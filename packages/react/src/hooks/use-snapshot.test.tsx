// @vitest-environment jsdom
import type { TableQuery } from '@halogenhq/core';
import { createSelection } from '@halogenhq/core/table';
import { act } from '@testing-library/react';
import { Suspense, useEffect, useState } from 'react';
import { createRoot, hydrateRoot, type Root } from 'react-dom/client';
import { renderToString } from 'react-dom/server';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { useSnapshot } from '@/hooks/use-snapshot';

type Selection = ReturnType<typeof newSelection>;

const query = { search: null, searchColumns: {}, filters: {}, tab: null } as unknown as TableQuery;
const newSelection = () => createSelection({ query, rows: ['1', '2'] });

function Count({ selection }: { selection: Selection }) {
    const count = useSnapshot(selection, ({ keys }) => keys.size);
    const [first] = useState(count);
    return <p data-first={first}>{count > 0 && <b>{count}</b>}</p>;
}

// `selects` selects a row once the page has hydrated, which is before its boundary does.
function Page({ selection, selects, more }: { selection: Selection; selects?: boolean; more?: boolean }) {
    useEffect(() => {
        if (selects) selection.toggle('1', true);
    }, [selects, selection]);
    return (
        <>
            <Count selection={selection} />
            <Suspense>
                <Count selection={selection} />
            </Suspense>
            {more && <Count selection={selection} />}
        </>
    );
}

let main: HTMLElement;
let root: Root;

const counts = () => [...main.querySelectorAll('p')].map(({ textContent }) => textContent);
const lastFirst = () => [...main.querySelectorAll('p')].at(-1)!.dataset.first;

beforeEach(() => {
    main = document.createElement('main');
    document.body.append(main);
});

afterEach(async () => {
    await act(async () => root.unmount());
    main.remove();
});

it('hydrates a boundary whose session has changed since as the server drew it, then shows the change', async () => {
    main.innerHTML = renderToString(<Page selection={newSelection()} />);
    const [, drawn] = main.querySelectorAll('p');
    const selection = newSelection();
    const problems: unknown[] = [];
    await act(async () => {
        root = hydrateRoot(main, <Page selection={selection} selects />, {
            onRecoverableError: (error) => problems.push(error),
        });
    });
    expect(problems).toEqual([]);
    expect(main.querySelectorAll('p')[1]).toBe(drawn);
    expect(counts()).toEqual(['1', '1']);

    await act(async () => selection.toggle('2', true));
    await act(async () => root.render(<Page selection={selection} more />));
    expect(counts()).toEqual(['2', '2', '2']);
    expect(lastFirst()).toBe('2');
});

it('starts a part of a page that the browser draws from what its session holds', async () => {
    const selection = newSelection();
    root = createRoot(main);
    await act(async () => root.render(<Page selection={selection} />));
    selection.toggle('1', true);
    await act(async () => root.render(<Page selection={selection} more />));
    expect(counts()).toEqual(['1', '1', '1']);
    expect(lastFirst()).toBe('1');
});
