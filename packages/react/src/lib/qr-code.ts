import { encode } from 'uqr';

/**
 * The QR code of `text` as one SVG path of its dark modules, one unit each, with the quiet zone of four modules that
 * the standard asks for, so that the page draws it in its own colours without HTML from a string.
 */
export function qrCode(text: string): { size: number; path: string } {
    const { data, size } = encode(text, { border: 4 });
    const path = data.flatMap((row, y) => row.map((dark, x) => (dark ? `M${x} ${y}h1v1h-1z` : ''))).join('');
    return { size, path };
}
