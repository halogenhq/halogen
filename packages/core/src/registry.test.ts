// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import {
    defineHalogenElement,
    registerHalogenComponent,
    registerHalogenEditorExtensions,
    registerHalogenElement,
    registerHalogenIcon,
    registerHalogenPage,
    registeredComponent,
    registeredEditorExtensions,
    registeredElement,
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
        expect(() => registerHalogenComponent('SelectFilter', load)).toThrow();
        registerHalogenComponent('PointPicker', load);
        expect(() => registerHalogenComponent('PointPicker', load)).toThrow();
        expect(() => registerHalogenPage('Halogen/Reports', load)).toThrow();
        registerHalogenPage('Reports', load);
        expect(() => registerHalogenPage('Reports', load)).toThrow();
        registerHalogenIcon('forge-hammer', []);
        expect(() => registerHalogenIcon('forge-hammer', [])).toThrow();
    });

    it("keeps a rich editor plugin's extensions by its name, once", async () => {
        const extensions = () => Promise.resolve({ default: ['callout'] });
        registerHalogenEditorExtensions('callouts', extensions);
        expect(await registeredEditorExtensions('callouts')?.()).toEqual({ default: ['callout'] });
        expect(registeredEditorExtensions('missing')).toBeUndefined();
        expect(() => registerHalogenEditorExtensions('callouts', extensions)).toThrow();
    });
});

describe('the custom elements', () => {
    it('keep their tags and loaders by name, for components and pages alike', () => {
        const define = () => Promise.resolve();
        registerHalogenElement('ReadingTime', 'forge-reading-time', define);
        registerHalogenElement('Masthead', 'forge-masthead', define);

        expect(registeredElement('ReadingTime')).toEqual({ tag: 'forge-reading-time', load: define });
        expect(registeredElement('Masthead')?.tag).toBe('forge-masthead');
        expect(registeredComponent('ReadingTime')).toBeUndefined();
        expect(registeredElement('missing')).toBeUndefined();
    });

    it('refuse a tag without a hyphen, a tag under halogen- and a name registered already', () => {
        const define = () => Promise.resolve();
        expect(() => registerHalogenElement('Byline', 'byline', define)).toThrow(/hyphen/);
        expect(() => registerHalogenElement('Byline', 'Forge-Byline', define)).toThrow(/hyphen/);
        expect(() => registerHalogenElement('Byline', 'halogen-byline', define)).toThrow(/halogen- prefix/);
        expect(() => registerHalogenElement('TextInput', 'forge-text-input', define)).toThrow(/registered already/);
        expect(() => registerHalogenElement('Halogen/Byline', 'forge-byline', define)).toThrow(/registered already/);

        registerHalogenElement('Byline', 'forge-byline', define);
        expect(() => registerHalogenElement('Byline', 'forge-byline-two', define)).toThrow(/registered already/);
        expect(() => registerHalogenComponent('Byline', load)).toThrow(/registered already/);
        expect(() => registerHalogenPage('Byline', load)).toThrow(/registered already/);
        registerHalogenComponent('Dateline', load);
        expect(() => registerHalogenElement('Dateline', 'forge-dateline', define)).toThrow(/registered already/);
    });

    it('resolve to their tag once the module defines it, or to nothing when it fails or defines none', async () => {
        const error = vi.spyOn(console, 'error').mockImplementation(() => {});
        const define = vi.fn(async () => customElements.define('forge-pull-quote', class extends HTMLElement {}));
        registerHalogenElement('PullQuote', 'forge-pull-quote', define);
        registerHalogenElement('Sidebar', 'forge-sidebar', () => Promise.resolve());
        registerHalogenElement('Broken', 'forge-broken', () => Promise.reject(new Error('offline')));

        expect(defineHalogenElement('PullQuote')).toBe(defineHalogenElement('PullQuote'));
        expect(await defineHalogenElement('PullQuote')).toBe('forge-pull-quote');
        expect(define).toHaveBeenCalledOnce();
        expect(await defineHalogenElement('Sidebar')).toBeUndefined();
        expect(await defineHalogenElement('Broken')).toBeUndefined();
        expect(await defineHalogenElement('Unregistered')).toBeUndefined();
        expect(error).toHaveBeenCalledTimes(2);
        error.mockRestore();
    });
});
