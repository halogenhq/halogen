import { describe, expect, expectTypeOf, it } from 'vitest';
import { BUILTINS, placement, unreachable } from './components';
import type { BuiltinComponent } from './contract.gen';

describe('BUILTINS', () => {
    it('names every built-in of the contract', () => {
        expectTypeOf<(typeof BUILTINS)[number]>().toEqualTypeOf<BuiltinComponent['component']>();
    });
});

describe('placement', () => {
    it("places a built-in in its parent's grid, but a tab or a step, which has no place of its own", () => {
        const section = { component: 'Section', heading: 'Story', children: [], columnSpan: { default: 2 } };
        expect(placement(section as unknown as BuiltinComponent)).toBe(section);
        expect(placement({ component: 'Tab', label: 'One', children: [] } as unknown as BuiltinComponent)).toEqual({});
        expect(placement({ component: 'Step', label: 'One', children: [] } as unknown as BuiltinComponent)).toEqual({});
    });
});

describe('unreachable', () => {
    it('names the built-in that a renderer has no case for', () => {
        const component = { component: 'Unknown' } as never;
        expect(() => unreachable(component)).toThrow('Unhandled built-in component {"component":"Unknown"}');
    });
});
