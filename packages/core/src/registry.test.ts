// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import {
    defineHalogenElement,
    hasFailedModule,
    loadAssetModules,
    moduleLoading,
    modulesOf,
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
    retryHostPart,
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
        expect(await registeredPage('Calendar')?.()).toEqual({ default: 'component' });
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
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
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

describe("a page's asset modules", () => {
    const host = { url: '/build/extensions.js' };
    const media = {
        url: '/vendor/media/media.js?id=1',
        components: ['MediaUpload'],
        stylesheets: ['/vendor/media/media.css?id=2'],
    };
    const redirects = { url: '/vendor/redirects/redirects.js?id=3', components: ['RedirectsNotice'] };
    const reports = { url: '/vendor/reports/reports.js?id=4', pages: ['ReportsPage'] };
    const assetModules = [host, media, redirects, reports];
    const notice = { component: 'RedirectsNotice', hook: 'pageEnd', props: null, resources: ['posts'] };
    const page = (component: string, props: object) => ({
        component,
        props: { ...props, panel: { assetModules, renderHooks: [notice] } },
    });

    it("are the host's, which list nothing, on every page", () => {
        expect(modulesOf(page('Halogen/Dashboard', {}))).toEqual([host]);
    });

    it("hold a plugin's on a page that shows its component, its render hook or its page", () => {
        const field = { type: 'custom', custom: 'field', component: 'MediaUpload', props: {} };
        expect(modulesOf(page('Halogen/Resources/Edit', { schema: { components: [field] } }))).toEqual([host, media]);
        expect(modulesOf(page('Halogen/Resources/Index', { resource: { slug: 'posts' } }))).toEqual([host, redirects]);
        expect(modulesOf(page('ReportsPage', {}))).toEqual([host, reports]);
    });

    it("hold a plugin's widget, and leave out a render hook that the page doesn't show", () => {
        const widget = { name: 'redirects', component: 'RedirectsNotice', columnSpan: 1 };
        expect(modulesOf(page('Halogen/Dashboard', { widgets: [widget] }))).toEqual([host, redirects]);
        expect(modulesOf(page('Halogen/Resources/Index', { resource: { slug: 'tags' } }))).toEqual([host]);
    });

    it("link a module's stylesheets before the panel's own, and load each module once", async () => {
        document.head.innerHTML =
            '<meta name="halogen-module-stylesheets" content=""><link rel="stylesheet" href="/panel.css">';
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const loading = loadAssetModules([media]);
        const link = document.head.querySelector<HTMLLinkElement>('link[href="/vendor/media/media.css?id=2"]');
        expect(link?.nextElementSibling?.getAttribute('name')).toBe('halogen-module-stylesheets');
        link?.dispatchEvent(new Event('load'));
        await loading;

        expect(moduleLoading('MediaUpload', assetModules)).toBeUndefined();
        expect(moduleLoading('RedirectsNotice', assetModules)).toBe(moduleLoading('RedirectsNotice', assetModules));
        expect(document.head.querySelectorAll('link[href="/vendor/media/media.css?id=2"]')).toHaveLength(1);
        await moduleLoading('RedirectsNotice', assetModules);
    });
});

describe('a name that no asset module registers', () => {
    it('is told to the developer once, beside the names that they register', async () => {
        vi.resetModules();
        const registry = await import('./registry');
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const missing = (name: string) => registry.describeMissing((key) => key, name, [{ url: '/build/app.js' }]);

        missing('Gauge');
        registry.registerHalogenComponent('Rating', load);
        registry.registerHalogenElement('Map', 'forge-map', load);
        missing('RatingInput');
        missing('RatingInput');

        expect(error.mock.calls.map(([failure]) => (failure as Error).message)).toEqual([
            'halogen: no asset module registers Gauge. The panel loads /build/app.js.',
            'halogen: no asset module registers RatingInput. The panel loads /build/app.js. They register Map, Rating: register it under the name that the server uses.',
        ]);
        error.mockRestore();
    });
});

describe('a part that failed to load', () => {
    it("asks for a custom element's code again", async () => {
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const load = vi
            .fn()
            .mockRejectedValueOnce(new Error('offline'))
            .mockImplementation(async () => customElements.define('forge-late', class extends HTMLElement {}));
        registerHalogenElement('Late', 'forge-late', load);
        expect(await defineHalogenElement('Late')).toBeUndefined();
        expect(hasFailedModule('Late', [])).toBe(true);

        await retryHostPart('Late', []);
        expect(await defineHalogenElement('Late')).toBe('forge-late');
        error.mockRestore();
    });

    it('imports an asset module again', async () => {
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const modules = [{ url: 'data:text/javascript,throw new Error("offline")', components: ['Chart'] }];
        await loadAssetModules(modules);
        expect(hasFailedModule('Chart', modules)).toBe(true);
        expect(moduleLoading('Chart', modules)).toBeUndefined();

        error.mockClear();
        await retryHostPart('Chart', modules);
        expect(error).toHaveBeenCalledOnce();
        error.mockRestore();
    });

    it('says nothing on a page that the user leaves, whose imports the browser cancels', async () => {
        vi.useFakeTimers();
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const cancelled = () => Promise.reject(new TypeError('Importing a module script failed.'));
        registerHalogenComponent('NextMeetup', cancelled);
        registerHalogenPage('Timetable', cancelled);
        registerHalogenEditorExtensions('footnotes', cancelled);
        registerHalogenElement('Seats', 'forge-seats', cancelled);
        window.dispatchEvent(new Event('beforeunload'));
        const failed = vi.fn();
        const loads = [registeredComponent('NextMeetup'), registeredPage('Timetable')];
        for (const load of [...loads, registeredEditorExtensions('footnotes')]) void load?.().catch(failed);
        void defineHalogenElement('Seats');
        const modules = [{ url: 'data:text/javascript,throw new Error("cancelled")', components: ['Venue'] }];
        void loadAssetModules(modules);
        await vi.advanceTimersByTimeAsync(9_000);
        expect(failed).not.toHaveBeenCalled();
        expect(error).not.toHaveBeenCalled();
        expect(hasFailedModule('Venue', modules)).toBe(false);

        // A download leaves the page where it is.
        await vi.advanceTimersByTimeAsync(1_000);
        expect(failed).toHaveBeenCalledTimes(3);
        expect(error).toHaveBeenCalledTimes(2);
        window.dispatchEvent(new Event('pageshow'));
        vi.useRealTimers();
        error.mockRestore();
    });
});
