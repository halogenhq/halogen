import { expect, it } from 'vitest';
import { isComposing } from './composition';

it('takes a key of an input method for its own, and the key that ends a composition in Safari', () => {
    expect(isComposing({ isComposing: true, keyCode: 229 })).toBe(true);
    expect(isComposing({ isComposing: false, keyCode: 229 })).toBe(true);
    expect(isComposing({ isComposing: false, keyCode: 13 })).toBe(false);
});
