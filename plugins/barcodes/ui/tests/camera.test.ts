// @vitest-environment jsdom
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { HALOGEN_CHANGE, requestJson } from '@halogenhq/core';
import { fireEvent, getByRole, getByText, queryByRole, waitFor } from '@testing-library/dom';
import { ZXING_WASM_SHA256 } from 'barcode-detector/ponyfill';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import '../src/barcodes-input.js';
import '../src/barcodes-scan.js';
import { textOf } from '../src/reader.js';
import { camera, scan } from './fixtures';

const detect = vi.hoisted(() => vi.fn());

vi.mock('@halogenhq/core', async (original) => ({
    ...(await original<object>()),
    requestJson: vi.fn(),
}));
vi.mock('barcode-detector/ponyfill', async (original) => ({
    ...(await original<object>()),
    BarcodeDetector: class {
        detect = detect;
    },
}));

type Element = HTMLElement & { updateComplete: Promise<boolean> };

beforeAll(() => {
    document.documentElement.lang = 'en';
    // jsdom opens no modal dialog and plays no video.
    HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
        this.open = true;
    };
    HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
        this.open = false;
        this.dispatchEvent(new Event('close'));
    };
    HTMLMediaElement.prototype.play = () => Promise.resolve();
    Object.defineProperty(HTMLVideoElement.prototype, 'videoWidth', { value: 1280 });
});

beforeEach(() => {
    detect.mockReset().mockResolvedValue([]);
});

afterEach(() => {
    document.body.replaceChildren();
    Reflect.deleteProperty(navigator, 'mediaDevices');
});

function withCamera(getUserMedia: () => Promise<unknown>) {
    Object.defineProperty(navigator, 'mediaDevices', { value: { getUserMedia }, configurable: true });
}

function stream(capabilities: Record<string, boolean> = {}) {
    const track = Object.assign(new EventTarget(), {
        stop: vi.fn(),
        getCapabilities: () => capabilities,
        applyConstraints: vi.fn().mockResolvedValue(undefined),
    });
    return { track, media: { getTracks: () => [track], getVideoTracks: () => [track] } };
}

async function mount(tag: string, props: Record<string, unknown>) {
    const element = Object.assign(document.createElement(tag), props) as Element;
    document.body.append(element);
    await element.updateComplete;
    return element;
}

const input = (props: Record<string, unknown> = {}) =>
    mount('barcodes-input', { props: { format: 'upc_a', camera }, controlId: 'code', ...props });

const press = (element: Element) => fireEvent.click(getByRole(element, 'button', { name: 'Use the camera' }));

const hint = 'Hold the code in front of the camera.';

describe('the camera of BarcodesInput', () => {
    it('writes the code that it reads and stops', async () => {
        const { track, media } = stream();
        withCamera(() => Promise.resolve(media));
        detect.mockResolvedValueOnce([]).mockResolvedValue([{ rawValue: '0036000291452', format: 'upc_a' }]);
        const element = await input();
        const changes: unknown[] = [];
        element.addEventListener(HALOGEN_CHANGE, (event) => changes.push((event as CustomEvent).detail));
        press(element);

        await waitFor(() => expect(changes).toEqual(['036000291452']));
        expect(track.stop).toHaveBeenCalled();
        await element.updateComplete;
        expect(element.querySelector('video')).toBeNull();
        expect(element.querySelector('input')!.value).toBe('036000291452');
        expect(getByRole(element, 'status').textContent!.trim()).toBe('036000291452');
        expect(document.activeElement).toBe(getByRole(element, 'button', { name: 'Use the camera' }));
    });

    it('stops as the user stops it, the tab is hidden or the field leaves', async () => {
        const leave = [
            (element: Element) => fireEvent.click(getByRole(element, 'button', { name: 'Stop the camera' })),
            () => {
                Object.defineProperty(document, 'hidden', { value: true, configurable: true });
                document.dispatchEvent(new Event('visibilitychange'));
                Reflect.deleteProperty(document, 'hidden');
            },
            (element: Element) => element.remove(),
        ];
        for (const go of leave) {
            const { track, media } = stream();
            withCamera(() => Promise.resolve(media));
            const element = await input();
            press(element);
            await waitFor(() => expect(detect).toHaveBeenCalled());
            expect(track.stop).not.toHaveBeenCalled();
            go(element);
            expect(track.stop).toHaveBeenCalled();
            element.remove();
            detect.mockClear();
        }
    });

    it('stops a camera that the browser gives once the field has left', async () => {
        const { track, media } = stream();
        let give: (media: unknown) => void = () => {};
        withCamera(() => new Promise((resolve) => (give = resolve)));
        const element = await input();
        press(element);
        await waitFor(() => getByText(element, hint));
        element.remove();
        give(media);
        await waitFor(() => expect(track.stop).toHaveBeenCalled());
        expect(detect).not.toHaveBeenCalled();
    });

    it.each([
        ['NotAllowedError', camera.refused],
        ['NotFoundError', camera.missing],
        ['NotReadableError', camera.busy],
        ['TypeError', camera.failed],
    ])('says what a %s means', async (name, problem) => {
        withCamera(() => Promise.reject(Object.assign(new Error('No camera'), { name })));
        const element = await input();
        press(element);
        await waitFor(() => getByText(element, problem));
    });

    it('turns the light of a camera that has one on and off', async () => {
        const { track, media } = stream({ torch: true });
        withCamera(() => Promise.resolve(media));
        const element = await input();
        press(element);
        const light = await waitFor(() => getByRole(element, 'button', { name: 'Flashlight' }));
        for (const isLit of [true, false]) {
            fireEvent.click(light);
            await waitFor(() => expect(light.getAttribute('aria-pressed')).toBe(String(isLit)));
            expect(track.applyConstraints).toHaveBeenLastCalledWith({ advanced: [{ torch: isLit }] });
        }
    });

    it('has no button without a camera to ask for, in a panel without one or on a disabled field', async () => {
        const shown = async (props: Record<string, unknown> = {}) => queryByRole(await input(props), 'button');
        expect(await shown()).toBeNull();
        withCamera(() => Promise.resolve(stream().media));
        expect(await shown({ props: { format: 'upc_a', camera: null } })).toBeNull();
        expect(await shown({ disabled: true })).toBeNull();
    });
});

describe('the camera of BarcodesScan', () => {
    it('searches for the code that it reads and stops with the window', async () => {
        const { track, media } = stream();
        withCamera(() => Promise.resolve(media));
        detect.mockResolvedValue([{ rawValue: '0012345000065', format: 'upc_e' }]);
        vi.mocked(requestJson).mockResolvedValue({ records: [] });
        const element = await mount('barcodes-scan', { props: { ...scan, camera } });
        fireEvent.click(getByRole(element, 'button', { name: 'Scan' }));
        press(element);

        await waitFor(() => getByText(element, 'Nothing here has the code 01234565.'));
        expect(requestJson).toHaveBeenCalledWith({
            method: 'post',
            url: scan.url,
            data: { code: '01234565' },
        });
        expect(track.stop).toHaveBeenCalledTimes(1);

        detect.mockResolvedValue([]);
        press(element);
        await waitFor(() =>
            expect(document.activeElement).toBe(getByRole(element, 'button', { name: 'Stop the camera' })),
        );
        element.querySelector('dialog')!.close();
        await waitFor(() => expect(track.stop).toHaveBeenCalledTimes(2));
    });
});

describe('textOf', () => {
    it.each([
        ['ean_13', '0036000291452', '0036000291452'],
        ['upc_a', '0036000291452', '036000291452'],
        ['upc_e', '0012345000065', '01234565'],
        ['upc_e', '0012000003455', '01234505'],
        ['upc_e', '0012300000451', '01234531'],
        ['upc_e', '0012340000053', '01234543'],
        ['qr_code', 'https://example.com', 'https://example.com'],
    ])('gives the code of a %s', (format, rawValue, code) => {
        expect(textOf({ rawValue, format })).toBe(code);
    });
});

it('has the WebAssembly that the library was built with', () => {
    const wasm = readFileSync(createRequire(import.meta.url).resolve('zxing-wasm/reader/zxing_reader.wasm'));
    expect(createHash('sha256').update(wasm).digest('hex')).toBe(ZXING_WASM_SHA256);
});
