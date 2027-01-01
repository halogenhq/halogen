import { code128, code39, datamatrix, drawingSVG, ean13, ean8, itf14, qrcode, upca, upce } from '@bwip-js/browser';

const CENTERED = { textxalign: 'center' };

// Each format's encoder, and the quiet zone that its standard asks for, on the left and on the right, in modules. The
// frame of an ITF-14 holds its own. The digits of a shop's codes have places of their own around the guard bars.
const LINEAR = {
    code_128: [code128, 10, 10, CENTERED],
    ean_13: [ean13, 11, 7],
    ean_8: [ean8, 7, 7],
    upc_a: [upca, 9, 9],
    upc_e: [upce, 9, 7],
    itf_14: [itf14, 2, 2, CENTERED],
    code_39: [code39, 10, 10, { ...CENTERED, hidestars: true }],
};

// The quiet zone on every side.
const MATRIX = { qr_code: [qrcode, 4], data_matrix: [datamatrix, 1] };

// A module is one unit wide in a linear code and two in the others.
const MODULE = 2;

// The library rounds what it draws to its own pixels, so more of them place the digits better.
const PRECISION = 4;

// The library takes the height of the bars in millimetres, 72 units to the inch.
const MM = 72 / 25.4;

const BARS = 34;
const WHITE = { backgroundcolor: 'FFFFFF' };

/**
 * Draws a code as an SVG, black on white with its quiet zone. Its text is paths, so it looks alike on every machine.
 * Throws if the code doesn't fit its format.
 * @param {{ code: string, format: string, hasText?: boolean, ratio?: number }} options `ratio` is the width over the
 *     height of the box that a linear code fills.
 * @returns {{ svg: string, width: number, height: number }}
 */
export function draw({ code, format, hasText = true, ratio }) {
    if (format in MATRIX) {
        const [encode, quiet] = MATRIX[format];
        return sized(encode({ text: code, scale: 1, padding: quiet * MODULE, ...WHITE }, drawingSVG()), 1);
    }
    const [encode, left, right, text] = LINEAR[format];
    const withBars = (units) => {
        const padding = { paddingleft: left, paddingright: right, paddingtop: 2, paddingbottom: 2 };
        const options = { text: code, scale: PRECISION, height: units / MM, includetext: hasText, ...text };
        return sized(encode({ ...options, ...padding, ...WHITE }, drawingSVG()), PRECISION);
    };
    const drawn = withBars(BARS);
    return ratio ? withBars(Math.max(BARS / 2, BARS + drawn.width / ratio - drawn.height)) : drawn;
}

function sized(svg, precision) {
    const [width, height] = /viewBox="0 0 (\d+) (\d+)"/
        .exec(svg)
        .slice(1)
        .map((units) => Number(units) / precision);
    return { svg, width, height };
}
