// The measures of a sheet of labels, in millimetres, and where each label goes on it.

/** @typedef {import('../resources/js/halogen/barcodes-labels.schema').LabelSize} LabelSize */

/** @param {LabelSize} size */
export const perSheet = ({ columns, rows }) => columns * rows;

/**
 * One item for each label to print, and the sheets that they fill from the place `start`, which counts from 1. Null is
 * a place that holds none.
 * @template T
 * @param {{ label: T, copies: number }[]} labels
 * @param {LabelSize} size
 * @param {number} start
 * @returns {(T | null)[][]}
 */
export function sheetsOf(labels, size, start) {
    const places = [
        ...Array(start - 1).fill(null),
        ...labels.flatMap(({ label, copies }) => Array(copies).fill(label)),
    ];
    if (places.length < start) return [];
    const count = perSheet(size);
    return Array.from({ length: Math.ceil(places.length / count) }, (_, sheet) =>
        places.slice(sheet * count, (sheet + 1) * count),
    );
}

// The size of a label's text, in millimetres, which leaves the code most of the label.
const textSize = ({ height }) => Math.min(Math.max(height * 0.1, 1.8), 4);

// The width over the height of what the code has of a label: without its padding and two lines of text.
/** @param {LabelSize} size */
export const codeRatio = (size, hasLines) =>
    (size.width - 3) / Math.max(size.height - 3 - (hasLines ? textSize(size) * 2.4 + 1 : 0), 1);

/**
 * The stylesheet of a size: the paper that the browser asks the printer for, without margins, and the grid of its
 * labels. A sheet is a little shorter than its paper, since one that rounds up goes on to an empty page.
 * @param {LabelSize} size
 */
export function sheetStyles(size) {
    const { paperWidth, paperHeight, columns, width, height, top, left, columnGap, rowGap } = size;
    return `
@page { size: ${paperWidth}mm ${paperHeight}mm; margin: 0; }
.halogen-barcodes-sheet {
    width: ${paperWidth}mm;
    height: ${paperHeight}mm;
    padding: ${top}mm 0 0 ${left}mm;
    grid-template-columns: repeat(${columns}, ${width}mm);
    grid-auto-rows: ${height}mm;
    gap: ${rowGap}mm ${columnGap}mm;
}
.halogen-barcodes-label { font-size: ${textSize(size)}mm; }
@media print { .halogen-barcodes-sheet { height: ${paperHeight - 0.1}mm; } }`;
}
