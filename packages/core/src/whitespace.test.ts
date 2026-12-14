import { expect, it } from 'vitest';
import { isBlankText, trim, trimEnd } from './whitespace';

it('treats next line as whitespace and keeps a byte order mark', () => {
    expect(isBlankText('\u0085\u3000')).toBe(true);
    expect(isBlankText('\ufeff')).toBe(false);
    expect(trim('\u0085\ufeff a \ufeff\u0085')).toBe('\ufeff a \ufeff');
    expect(trimEnd(' a\u0085')).toBe(' a');
});
