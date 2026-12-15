import { encode } from 'uqr';

// One SVG path of the dark modules, one unit each, so that the page draws the code in its own colours without HTML from
// a string. The border is the quiet zone of four modules that the standard asks for.
export function qrCode(text: string): { size: number; path: string } {
    const { data, size } = encode(text, { border: 4 });
    const path = data.flatMap((row, y) => row.map((dark, x) => (dark ? `M${x} ${y}h1v1h-1z` : ''))).join('');
    return { size, path };
}
