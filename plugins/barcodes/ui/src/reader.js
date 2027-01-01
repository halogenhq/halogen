import { BarcodeDetector, prepareZXingModule } from 'barcode-detector/ponyfill';
import wasm from 'zxing-wasm/reader/zxing_reader.wasm?url&no-inline';

// The library fetches it from a CDN by default, which the panel's policy refuses.
prepareZXingModule({ overrides: { locateFile: () => wasm } });

/**
 * Reads a code of one of `formats`, the names of the contract's formats, from a frame of the camera.
 * @param {string[]} formats
 * @returns {(frame: HTMLVideoElement) => Promise<string | undefined>}
 */
export function readerOf(formats) {
    const detector = new BarcodeDetector({ formats });
    return async (frame) => {
        const [found] = await detector.detect(frame);
        return found && textOf(found);
    };
}

// The long forms that a UPC-E stands for, by the last digit of its six.
const SHORT = [
    [
        /^(\d)(\d\d)([0-2])0000(\d{3})(\d)$/,
        (_, system, maker, last, item, check) => system + maker + item + last + check,
    ],
    [/^(\d)(\d{3})00000(\d\d)(\d)$/, (_, system, maker, item, check) => `${system}${maker}${item}3${check}`],
    [/^(\d)(\d{4})00000(\d)(\d)$/, (_, system, maker, item, check) => `${system}${maker}${item}4${check}`],
    [/^(\d)(\d{5})0000([5-9])(\d)$/, (_, system, maker, item, check) => system + maker + item + check],
];

/**
 * The code as its bars show it: the library gives the 13 digits of an EAN-13 for a UPC-A and a UPC-E.
 * @param {{ rawValue: string, format: string }} found
 */
export function textOf({ rawValue, format }) {
    if (format !== 'upc_a' && format !== 'upc_e') return rawValue;
    const long = rawValue.length === 13 ? rawValue.slice(1) : rawValue;
    const [pattern, shorten] = (format === 'upc_e' && SHORT.find(([pattern]) => pattern.test(long))) || [];
    return pattern ? long.replace(pattern, shorten) : long;
}
