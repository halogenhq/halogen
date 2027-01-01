import type { BarcodesLabelsProps } from '../resources/js/halogen/barcodes-labels.schema';
import type { BarcodesScanProps } from '../resources/js/halogen/barcodes-scan.schema';

export const camera: NonNullable<BarcodesScanProps['camera']> = {
    use: 'Use the camera',
    hint: 'Hold the code in front of the camera.',
    light: 'Flashlight',
    stop: 'Stop the camera',
    refused: "The browser lets this page use no camera. Allow it in the page's settings, or type the code.",
    missing: 'This device has no camera. Type the code.',
    busy: 'Another application uses the camera. Close it, or type the code.',
    failed: "The camera can't read codes now. Type the code.",
};

export const scan: BarcodesScanProps = {
    url: '/admin/barcodes/scan',
    labels: {
        scan: 'Scan',
        title: 'Scan a code',
        code: 'Scan or type a code',
        searching: 'Looking for :code',
        none: 'Nothing here has the code :code.',
        several: 'Several records have the code :code.',
        failed: 'The search failed. Scan the code again.',
        close: 'Close',
    },
    camera: null,
};

export const sheet: BarcodesLabelsProps['sizes'][number] = {
    name: 'Two by two',
    paperWidth: 100,
    paperHeight: 60,
    columns: 2,
    rows: 2,
    width: 48,
    height: 28,
    top: 2,
    left: 1,
    columnGap: 2,
    rowGap: 0,
};

export const roll = {
    ...sheet,
    name: '62 × 29 mm',
    paperWidth: 62,
    paperHeight: 29,
    columns: 1,
    rows: 1,
    width: 62,
    height: 29,
    top: 0,
    left: 0,
    columnGap: 0,
};

export const labels: BarcodesLabelsProps = {
    format: 'ean_13',
    hasText: true,
    labels: [
        { code: '4006381333931', text: 'Linen shirt', quantity: 3 },
        { code: '5901234123457', text: null, quantity: 0 },
    ],
    hasQuantities: true,
    skipped: 1,
    sizes: [sheet, roll],
    mostLabels: 2000,
    words: {
        paper: 'Paper',
        copies: 'Copies',
        byQuantity: 'By quantity',
        oneOfEach: 'One of each',
        start: 'Start at label',
        print: 'Print',
        labels: ':count label|:count labels',
        sheets: ':count sheet|:count sheets',
        tooMany: 'The browser prints at most :count labels at once. Choose fewer copies or records.',
        skipped:
            ':count record has no code that fits, so it has no label.|:count records have no code that fits, so they have no labels.',
        scale: 'In the print window, choose the same paper and keep the scale at 100%.',
        preview: 'Preview of the sheets',
    },
};
