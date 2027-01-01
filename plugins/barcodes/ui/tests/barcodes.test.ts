// @vitest-environment jsdom
import { HALOGEN_CHANGE, HALOGEN_VISIT, requestJson } from '@halogenhq/core';
import { fireEvent, getAllByRole, getByLabelText, getByRole, queryByRole, waitFor } from '@testing-library/dom';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import '../src/barcodes-image.js';
import '../src/barcodes-input.js';
import '../src/barcodes-labels.js';
import '../src/barcodes-scan.js';
import { draw } from '../src/draw.js';
import { sheetsOf, sheetStyles } from '../src/sheets.js';
import { labels, roll, scan, sheet } from './fixtures';

vi.mock('@halogenhq/core', async (original) => ({ ...(await original<object>()), requestJson: vi.fn() }));

type Element = HTMLElement & { updateComplete: Promise<boolean> };

beforeAll(() => {
    document.documentElement.lang = 'en';
    // jsdom opens no modal dialog.
    HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
        this.open = true;
    };
    HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
        this.open = false;
        this.dispatchEvent(new Event('close'));
    };
});

afterEach(() => {
    vi.unstubAllGlobals();
    document.body.replaceChildren();
});

async function mount(tag: string, props: Record<string, unknown>, parent: HTMLElement = document.body) {
    const element = Object.assign(document.createElement(tag), props) as Element;
    parent.append(element);
    await element.updateComplete;
    return element;
}

describe('draw', () => {
    it.each([
        ['code_128', 'ORD-1042'],
        ['ean_13', '4006381333931'],
        ['ean_8', '96385074'],
        ['upc_a', '036000291452'],
        ['upc_e', '01234565'],
        ['itf_14', '15400141288763'],
        ['code_39', 'ABC-123'],
        ['qr_code', 'https://example.com/trực-tiếp'],
        ['data_matrix', 'ORD-1042'],
    ])('draws a code as %s', (format, code) => {
        const { svg, width, height } = draw({ code, format });
        expect(svg).toMatch(/^<svg viewBox=/);
        expect(svg).toContain('fill="#FFFFFF"');
        expect(width).toBeGreaterThan(20);
        expect(height).toBeGreaterThan(20);
    });

    it('fits the bars to a box', () => {
        const { width, height } = draw({ code: '4006381333931', format: 'ean_13', ratio: 2 });
        expect(width / height).toBeCloseTo(2, 1);
    });

    it('refuses a wrong check digit', () => {
        expect(() => draw({ code: '4006381333932', format: 'ean_13' })).toThrow();
    });
});

describe('BarcodesImage', () => {
    it('draws from its attributes, as on a page that becomes a PDF', () => {
        document.body.innerHTML = '<barcodes-image value="ORD-1042" format="code_128" without-text></barcodes-image>';
        expect(getByRole(document.body, 'img', { name: 'ORD-1042' }).tagName).toBe('svg');
    });

    it('shows nothing without a code', async () => {
        const element = await mount('barcodes-image', { props: { format: 'code_128', hasText: true }, value: null });
        expect(element.childNodes).toHaveLength(0);
    });
});

describe('BarcodesInput', () => {
    it("keeps the scanner's Enter from the form and goes on to the next input", async () => {
        const form = document.body.appendChild(document.createElement('form'));
        const submit = vi.fn((event: Event) => event.preventDefault());
        form.addEventListener('submit', submit);
        const element = await mount(
            'barcodes-input',
            { props: { format: 'code_128', camera: null }, controlId: 'code' },
            form,
        );
        form.insertAdjacentHTML('beforeend', '<button>Save</button><input type="hidden"><input id="name">');
        const control = element.querySelector('input')!;
        const changes: unknown[] = [];
        form.addEventListener(HALOGEN_CHANGE, (event) => changes.push((event as CustomEvent).detail));

        control.focus();
        fireEvent.input(control, { target: { value: 'ORD-1042 ' } });
        const isLeftAlone = fireEvent.keyDown(control, { key: 'Enter' });

        expect(isLeftAlone).toBe(false);
        expect(submit).not.toHaveBeenCalled();
        expect(changes).toEqual(['ORD-1042 ', 'ORD-1042']);
        expect(document.activeElement?.id).toBe('name');
    });

    it('stays where it is as the last input, and never goes to a button', async () => {
        const form = document.body.appendChild(document.createElement('form'));
        const element = await mount(
            'barcodes-input',
            { props: { format: 'ean_13', camera: null }, value: '4006381333931' },
            form,
        );
        form.insertAdjacentHTML('beforeend', '<button>Save</button>');
        const control = element.querySelector('input')!;
        control.focus();
        fireEvent.keyDown(control, { key: 'Enter' });
        expect(document.activeElement).toBe(control);
    });
});

describe('BarcodesScan', () => {
    const order = { title: '#1042', label: 'Order', url: '/admin/orders/7' };
    const product = { title: 'Linen shirt', label: 'Product', url: '/admin/products/3' };

    async function open(answer: () => Promise<unknown>) {
        const request = vi.mocked(requestJson).mockReset().mockImplementation(answer);
        const element = await mount('barcodes-scan', { props: scan });
        const visits: unknown[] = [];
        element.addEventListener(HALOGEN_VISIT, (event) => visits.push((event as CustomEvent).detail));
        fireEvent.click(getByRole(element, 'button', { name: 'Scan' }));
        const input = getByLabelText<HTMLInputElement>(element, 'Scan or type a code');
        const read = (code: string) => {
            input.value = code;
            fireEvent.submit(input.form!);
        };
        return { element, request, input, read, visits };
    }

    const found = (...records: unknown[]) => Promise.resolve({ records });

    it('opens the one record that has the code', async () => {
        const { element, request, input, read, visits } = await open(() => found(order));
        expect(document.activeElement).toBe(input);
        read(' 10&42 ');
        await waitFor(() => expect(visits).toEqual([{ url: order.url }]));
        expect(request).toHaveBeenCalledWith({ method: 'post', url: scan.url, data: { code: '10&42' } });
        expect(element.querySelector('dialog')!.open).toBe(false);
    });

    it('lists several, each a link to its page', async () => {
        const { element, read, visits } = await open(() => found(order, product));
        read('1042');
        await waitFor(() => expect(getAllByRole(element, 'link')).toHaveLength(2));
        expect(getByRole(element, 'status').textContent).toContain('Several records have the code 1042.');
        expect(visits).toEqual([]);
        fireEvent.click(getByRole(element, 'link', { name: /Linen shirt/ }));
        expect(visits).toEqual([{ url: product.url }]);
    });

    it('says that nothing has the code, and is ready for the next', async () => {
        const { element, input, read, visits } = await open(() => found());
        read('<b>9</b>');
        await waitFor(() =>
            expect(getByRole(element, 'status').textContent).toContain('Nothing here has the code <b>9</b>.'),
        );
        expect(input.value).toBe('');
        expect(document.activeElement).toBe(input);
        expect(visits).toEqual([]);
    });

    it('says when the search fails', async () => {
        const { element, read } = await open(() => Promise.reject(new Error('500')));
        read('1042');
        await waitFor(() => expect(getByRole(element, 'status').textContent).toContain('The search failed.'));
    });

    it('searches for no empty code', async () => {
        const { request, read } = await open(() => found());
        read('  ');
        expect(request).not.toHaveBeenCalled();
    });
});

describe('BarcodesLabels', () => {
    const sheets = (element: HTMLElement) => [...element.querySelectorAll('.halogen-barcodes-sheet')];
    const printed = (element: HTMLElement) => element.querySelectorAll('.halogen-prints-alone svg').length;

    it('prints as many as each record needs, and leaves the used labels of the sheet', async () => {
        const print = vi.fn();
        vi.stubGlobal('print', print);
        const element = await mount('barcodes-labels', { props: labels });
        expect(printed(element)).toBe(3);
        expect(sheets(element)).toHaveLength(1);
        expect(element.textContent).toContain('3 labels · 1 sheet');
        expect(element.textContent).toContain('1 record has no code that fits, so it has no label.');

        fireEvent.change(getByLabelText(element, 'Start at label'), { target: { value: '3' } });
        await element.updateComplete;
        expect(sheets(element)).toHaveLength(2);
        expect(sheets(element)[0].children[1].childElementCount).toBe(0);

        fireEvent.click(getByRole(element, 'button', { name: 'Print' }));
        expect(print).toHaveBeenCalledOnce();
    });

    it('prints one of each', async () => {
        const element = await mount('barcodes-labels', { props: labels });
        fireEvent.change(getByLabelText(element, 'Copies'), { target: { value: 'one' } });
        await element.updateComplete;
        expect(printed(element)).toBe(2);
    });

    it('takes a number of copies for records without quantities', async () => {
        const element = await mount('barcodes-labels', { props: { ...labels, hasQuantities: false } });
        expect(printed(element)).toBe(2);
        fireEvent.change(getByRole(element, 'spinbutton', { name: 'Copies' }), { target: { value: '2' } });
        await element.updateComplete;
        expect(printed(element)).toBe(4);
    });

    it('asks the browser for the paper of the chosen size while the page is open', async () => {
        const page = () => [...document.head.querySelectorAll('style')].map((style) => style.textContent).join('');
        const element = await mount('barcodes-labels', { props: labels });
        expect(page()).toContain('@page { size: 100mm 60mm; margin: 0; }');
        fireEvent.change(getByLabelText(element, 'Paper'), { target: { value: '1' } });
        await element.updateComplete;
        expect(page()).toContain('@page { size: 62mm 29mm; margin: 0; }');
        expect(queryByRole(element, 'spinbutton', { name: 'Start at label' })).toBeNull();
        expect(sheets(element)).toHaveLength(3);
        element.remove();
        expect(page()).not.toContain('@page');
    });

    it('draws nothing over the limit', async () => {
        const element = await mount('barcodes-labels', { props: { ...labels, mostLabels: 2 } });
        expect(element.textContent).toContain('The browser prints at most 2 labels at once.');
        expect(getByRole<HTMLButtonElement>(element, 'button', { name: 'Print' }).disabled).toBe(true);
        expect(sheets(element)).toHaveLength(0);
    });
});

describe('the sheets', () => {
    it('fills each place from the first free one', () => {
        const copies = [
            { label: 'a', copies: 2 },
            { label: 'b', copies: 0 },
            { label: 'c', copies: 3 },
        ];
        expect(sheetsOf(copies, sheet, 4)).toEqual([
            [null, null, null, 'a'],
            ['a', 'c', 'c', 'c'],
        ]);
        expect(sheetsOf(copies, roll, 1)).toHaveLength(5);
        expect(sheetsOf([], sheet, 3)).toEqual([]);
    });

    it('is as large as the paper', () => {
        const styles = sheetStyles(sheet);
        expect(styles).toContain('grid-template-columns: repeat(2, 48mm);');
        expect(styles).toContain('padding: 2mm 0 0 1mm;');
    });
});
