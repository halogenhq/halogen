// @vitest-environment jsdom
import { HALOGEN_CHANGE } from '@halogenhq/core';
import { fireEvent, getByRole, queryByRole, waitFor } from '@testing-library/dom';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { entryProps, painted, padProps, resizeTo, saved } from './fixtures';
import '../src/signature-entry.js';
import '../src/signature-field.js';

type Field = HTMLElement & Record<string, unknown> & { updateComplete: Promise<unknown> };

async function field(properties: Record<string, unknown> = {}) {
    const element = document.createElement('signature-field') as Field;
    const changes: unknown[] = [];
    element.addEventListener(HALOGEN_CHANGE, (event) => changes.push((event as CustomEvent).detail));
    const upload = vi.fn((_file: File, _options: { signal: AbortSignal }) => Promise.resolve('token'));
    Object.assign(element, { props: padProps, value: null, controlId: 'receipt', upload, ...properties });
    document.body.append(element);
    await element.updateComplete;
    return { element, changes, upload };
}

const box = (element: Element) => element.querySelector('canvas')!;
const input = (element: Element) => element.querySelector('input')!;
const status = (element: Element) => getByRole(element as HTMLElement, 'status').textContent;
const press = (element: Element, name: string) =>
    fireEvent.click(getByRole(element as HTMLElement, 'button', { name }));
const type = (element: Element, value: string) => fireEvent.input(input(element), { target: { value } });

function draw(element: Element, from: [number, number], to: [number, number]) {
    const point = (type: string, target: EventTarget, [clientX, clientY]: [number, number], buttons: number) =>
        target.dispatchEvent(
            new PointerEvent(type, {
                bubbles: true,
                cancelable: true,
                pointerId: 1,
                pressure: 0.5,
                clientX,
                clientY,
                buttons,
            }),
        );
    point('pointerdown', box(element), from, 1);
    point('pointermove', window, to, 1);
    point('pointerup', window, to, 0);
}

beforeEach(() => {
    painted.length = 0;
    resizeTo(480);
});
afterEach(() => document.body.replaceChildren());

it('signs by keyboard alone, with the name as the signature', async () => {
    const { element, changes, upload } = await field();
    type(element, '  Nguyễn Thị Ánh ');
    press(element, 'Use the name as the signature');
    expect(painted.findLast(({ name }) => name === 'fillText')?.args[0]).toBe('Nguyễn Thị Ánh');
    press(element, 'Accept');
    await waitFor(() => expect(changes.at(-1)).toEqual({ signer: 'Nguyễn Thị Ánh', method: 'typed', upload: 'token' }));
    expect(upload).toHaveBeenCalledTimes(1);
    const [file] = upload.mock.calls[0];
    expect([file.name, file.type]).toEqual(['signature.png', 'image/png']);
    await waitFor(() => expect(document.activeElement?.textContent?.trim()).toBe('Sign again'));
    expect(input(element).readOnly).toBe(true);
    expect(box(element)).toBeNull();
    expect(getByRole(element, 'img', { name: 'Signature of Nguyễn Thị Ánh' })).toBeDefined();
});

it('takes what the signer draws', async () => {
    const { element, changes } = await field();
    draw(element, [10, 10], [60, 40]);
    // A save before the signer accepts must not drop the strokes in silence.
    expect(changes).toEqual([{ signer: '' }]);
    type(element, 'Mai');
    press(element, 'Accept');
    await waitFor(() => expect(changes.at(-1)).toEqual({ signer: 'Mai', method: 'drawn', upload: 'token' }));
});

it('asks for what is missing', async () => {
    const { element, upload } = await field();
    press(element, 'Accept');
    await waitFor(() => expect(status(element)).toBe("Type the signer's name first."));
    expect(document.activeElement).toBe(input(element));
    type(element, 'Mai');
    press(element, 'Accept');
    await waitFor(() => expect(status(element)).toBe('Sign in the box first, or use the name as the signature.'));
    expect(upload).not.toHaveBeenCalled();
});

it('takes back a stroke at a time, and the whole drawing', async () => {
    const { element, changes } = await field();
    draw(element, [10, 10], [60, 40]);
    draw(element, [70, 10], [90, 40]);
    press(element, 'Undo');
    await waitFor(() => expect(status(element)).toBe('The last stroke is gone.'));
    press(element, 'Undo');
    await waitFor(() => expect(status(element)).toBe('The box is empty.'));
    expect(changes.at(-1)).toBeNull();
    draw(element, [10, 10], [60, 40]);
    press(element, 'Clear');
    expect(changes.at(-1)).toBeNull();
});

it('lets a stroke take the place of the name', async () => {
    const { element, changes } = await field();
    type(element, 'Mai');
    press(element, 'Use the name as the signature');
    draw(element, [10, 10], [60, 40]);
    press(element, 'Accept');
    await waitFor(() => expect(changes.at(-1)).toEqual({ signer: 'Mai', method: 'drawn', upload: 'token' }));
});

it('fits a long name, and writes it again as it changes', async () => {
    const { element } = await field();
    type(element, 'Nguyễn Thị Ánh Tuyết Hồng Nhung');
    press(element, 'Use the name as the signature');
    const context = box(element).getContext('2d')!;
    const size = Number(/([\d.]+)px/.exec(context.font)![1]);
    expect((31 * size) / 2).toBeCloseTo(480 * 0.9);
    type(element, 'Ánh');
    expect(painted.findLast(({ name }) => name === 'fillText')?.args[0]).toBe('Ánh');
});

it('draws the strokes again when the box resizes', async () => {
    const { element, changes } = await field();
    draw(element, [10, 10], [60, 40]);
    expect(box(element).width).toBe(960);
    painted.length = 0;
    resizeTo(240);
    expect([box(element).width, box(element).height]).toEqual([480, 240]);
    // The last point of the stroke, at half its place.
    const points = painted.filter(({ name }) => name === 'moveTo').map(({ args }) => args[0] as number);
    expect(points.length).toBeGreaterThan(0);
    expect(Math.max(...points)).toBeLessThanOrEqual(30);
    type(element, 'Mai');
    press(element, 'Accept');
    await waitFor(() => expect(changes.at(-1)).toMatchObject({ method: 'drawn', upload: 'token' }));
});

it('says why the upload failed, and keeps the signature', async () => {
    const { element, changes } = await field({ upload: () => Promise.reject(new Error('The file is too large.')) });
    type(element, 'Mai');
    press(element, 'Use the name as the signature');
    press(element, 'Accept');
    await waitFor(() => expect(status(element)).toBe('The file is too large.'));
    expect(changes.at(-1)).toEqual({ signer: 'Mai' });
    await waitFor(() => expect(document.activeElement?.textContent?.trim()).toBe('Accept'));
});

it('drops an accepted signature to sign again', async () => {
    const { element, changes } = await field();
    type(element, 'Mai');
    press(element, 'Use the name as the signature');
    press(element, 'Accept');
    await waitFor(() => expect(queryByRole(element, 'button', { name: 'Sign again' })).not.toBeNull());
    press(element, 'Sign again');
    await waitFor(() => expect(box(element)).not.toBeNull());
    expect(changes.at(-1)).toEqual({ signer: 'Mai' });
    expect(input(element).value).toBe('Mai');
});

it('offers to clear a saved signature, and to keep it after all', async () => {
    const value = { ...saved, clearable: true };
    const { element, changes } = await field({ value });
    press(element, 'Clear the signature');
    await waitFor(() => expect(status(element)).toBe('Saving the form clears the signature.'));
    expect(changes).toEqual([null]);
    press(element, 'Keep the signature');
    await waitFor(() => expect(queryByRole(element, 'img', { name: 'Signature of Nguyễn Thị Ánh' })).not.toBeNull());
    expect(changes.at(-1)).toEqual(value);
});

it('follows a value that the form sets, and keeps its own', async () => {
    const { element, changes } = await field();
    draw(element, [10, 10], [60, 40]);
    element.value = changes.at(-1);
    await element.updateComplete;
    press(element, 'Undo');
    await waitFor(() => expect(status(element)).toBe('The box is empty.'));
    type(element, 'Mai');
    element.value = [];
    await element.updateComplete;
    expect(input(element).value).toBe('');
    element.value = saved;
    await element.updateComplete;
    expect(box(element)).toBeNull();
    expect(input(element).value).toBe('Nguyễn Thị Ánh');
});

it('reads the empty list of a server as an unsigned record', async () => {
    const element = document.createElement('signature-entry') as Field;
    Object.assign(element, { props: entryProps, value: [] });
    document.body.append(element);
    await element.updateComplete;
    expect(element.textContent).toContain('Not signed');
});
