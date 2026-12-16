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
        expect(() => registerHalogenComponent('TextInput', load)).toThrow('TextInput is a built-in');
        expect(() => registerHalogenComponent('SelectFilter', load)).toThrow('SelectFilter is a built-in');
        expect(() => registerHalogenComponent('TextColumn', load)).toThrow('TextColumn is a built-in');
        expect(() => registerHalogenPage('IconColumn', load)).toThrow('IconColumn is a built-in');
        expect(() => registerHalogenComponent('Halogen/Map', load)).toThrow(
            'Halogen/Map uses the reserved Halogen/ prefix',
        );
        registerHalogenComponent('PointPicker', load);
        expect(() => registerHalogenComponent('PointPicker', load)).toThrow(
            'Another module already registered PointPicker',
        );
        expect(() => registerHalogenPage('Halogen/Reports', load)).toThrow(
            'Halogen/Reports uses the reserved Halogen/ prefix',
        );
        registerHalogenPage('Reports', load);
        expect(() => registerHalogenPage('Reports', load)).toThrow('Another module already registered Reports');
        registerHalogenIcon('forge-hammer', []);
        expect(() => registerHalogenIcon('forge-hammer', [])).toThrow('already registered the icon forge-hammer');
    });

    it("keeps a rich editor extension's TipTap extensions by its name, once", async () => {
        const extensions = () => Promise.resolve({ default: ['callout'] });
        registerHalogenEditorExtensions('callouts', extensions);
        expect(await registeredEditorExtensions('callouts')?.()).toEqual({ default: ['callout'] });
        expect(registeredEditorExtensions('missing')).toBeUndefined();
        expect(() => registerHalogenEditorExtensions('callouts', extensions)).toThrow(
            'already registered the editor extensions callouts',
        );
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
        expect(() => registerHalogenElement('TextInput', 'forge-text-input', define)).toThrow(
            'TextInput is a built-in',
        );
        expect(() => registerHalogenElement('Halogen/Byline', 'forge-byline', define)).toThrow(
            'Halogen/Byline uses the reserved Halogen/ prefix',
        );

        registerHalogenElement('Byline', 'forge-byline', define);
        expect(() => registerHalogenElement('Byline', 'forge-byline-two', define)).toThrow(
            /Another module already registered Byline/,
        );
        expect(() => registerHalogenComponent('Byline', load)).toThrow(/Another module already registered Byline/);
        expect(() => registerHalogenPage('Byline', load)).toThrow(/Another module already registered Byline/);
        registerHalogenComponent('Dateline', load);
        expect(() => registerHalogenElement('Dateline', 'forge-dateline', define)).toThrow(
            /Another module already registered Dateline/,
        );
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
