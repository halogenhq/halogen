// @vitest-environment jsdom
import { fireEvent, getByRole, waitFor } from '@testing-library/dom';
import { beforeAll, expect, it, vi } from 'vitest';
import '../src/barcodes-input.js';
import '../src/barcodes-scan.js';
import { camera, scan } from './fixtures';

vi.mock('../src/barcodes-camera.js', () => {
    throw new Error('offline');
});

beforeAll(() => {
    // jsdom opens no modal dialog.
    HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
        this.open = true;
    };
    Object.defineProperty(navigator, 'mediaDevices', { value: { getUserMedia: vi.fn() } });
});

it.each([
    ['barcodes-input', { format: 'upc_a', camera }],
    ['barcodes-scan', { ...scan, camera }],
])('says that the camera of %s failed to load', async (tag, props) => {
    const element = Object.assign(document.createElement(tag), { props });
    document.body.append(element);
    await waitFor(() => expect(element.querySelector('input')).not.toBeNull());
    element.querySelector('dialog')?.showModal();
    fireEvent.click(getByRole(element, 'button', { name: 'Use the camera' }));

    await waitFor(() => expect(getByRole(element, 'status').textContent).toContain(camera.failed));
    expect(getByRole(element, 'button', { name: 'Use the camera' })).toBeDefined();
});
