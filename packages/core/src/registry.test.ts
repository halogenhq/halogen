import { describe, expect, it } from 'vitest';
import {
    registerHalogenComponent,
    registerHalogenIcon,
    registerHalogenPage,
    registeredComponent,
    registeredIcon,
    registeredPage,
    type IconNode,
} from './registry';

const load = () => Promise.resolve({ default: 'component' });

describe('the registry', () => {
    it('keeps the loaders of components and pages, and the nodes of icons, by name', async () => {
        const anvil: IconNode = [['path', { d: 'M4 10h20v4H4z' }]];
        registerHalogenComponent('MapPicker', load);
        registerHalogenPage('Calendar', load);
        registerHalogenIcon('forge-anvil', anvil);

        expect(await registeredComponent('MapPicker')?.()).toEqual({ default: 'component' });
        expect(registeredPage('Calendar')).toBe(load);
        expect(registeredIcon('forge-anvil')).toBe(anvil);
        expect(registeredComponent('Calendar')).toBeUndefined();
        expect(registeredPage('MapPicker')).toBeUndefined();
        expect(registeredIcon('missing')).toBeUndefined();
    });

    it("refuses a built-in's name, Halogen's page namespace and a second registration", () => {
        expect(() => registerHalogenComponent('TextInput', load)).toThrow();
        registerHalogenComponent('PointPicker', load);
        expect(() => registerHalogenComponent('PointPicker', load)).toThrow();
        expect(() => registerHalogenPage('Halogen/Reports', load)).toThrow();
        registerHalogenPage('Reports', load);
        expect(() => registerHalogenPage('Reports', load)).toThrow();
        registerHalogenIcon('forge-hammer', []);
        expect(() => registerHalogenIcon('forge-hammer', [])).toThrow();
    });
});
