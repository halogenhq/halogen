import { expect, it } from 'vitest';
import { hasLoadedProp } from './loaded-prop';

it('is done with a prop that the page has or rescued', () => {
    expect(hasLoadedProp({ props: {} }, 'tenants')).toBe(false);
    expect(hasLoadedProp({ props: { tenants: [] } }, 'tenants')).toBe(true);
    expect(hasLoadedProp({ props: {}, rescuedProps: ['activity'] }, 'tenants')).toBe(false);
    expect(hasLoadedProp({ props: {}, rescuedProps: ['tenants'] }, 'tenants')).toBe(true);
});
