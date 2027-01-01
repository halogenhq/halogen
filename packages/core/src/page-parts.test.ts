import { describe, expect, it, vi } from 'vitest';
import type { Component, Operation } from './contract.gen';
import { pageStarter, startControls, type FormPart, type PagePart } from './page-parts';

const field = (component: string, extra: object = {}) => ({ component, name: component, ...extra }) as Component;
const form = (...components: Component[]) => ({ components });
const frame = { headerWidgets: [], footerWidgets: [] };

// Imports nothing, and writes down each part whose import starts.
function recorder(started: string[]) {
    return new Proxy({} as Record<FormPart | PagePart | 'infolistLocaleSwitcher', () => Promise<unknown>>, {
        get: (_, part: string) => () => Promise.resolve(started.push(part)),
    });
}

function starter(started: string[], narrow = false) {
    return pageStarter(recorder(started), recorder(started), () => narrow);
}

function start(component: string, props: object, url = '/admin', narrow = false) {
    const started: string[] = [];
    starter(started, narrow).startChunks({ component, url, props });
    return started.sort();
}

function startForm(components: Component[], operation: Operation) {
    const started: string[] = [];
    void startControls(recorder(started), components, operation);
    return started;
}

describe("a page's parts", () => {
    it("are a form's controls, nested ones included", () => {
        const schema = form(field('TextInput'), field('Tabs', { children: [field('Select')] }));
        expect(start('Halogen/Resources/Create', { resource: { form: schema } })).toEqual([
            'Select',
            'Tabs',
            'TextInput',
        ]);
    });

    it("are an auth page's controls", () => {
        expect(start('Halogen/Auth/Register', { form: form(field('Select')) })).toEqual(['Select']);
    });

    it("are a dashboard's figures, charts, tables, filters' controls and header actions", () => {
        const dashboard = {
            widgets: [{ component: 'StatsOverviewWidget' }, { component: 'ChartWidget' }, { component: 'TableWidget' }],
            filters: form(field('DateTimePicker')),
            headerActions: [{ name: 'export' }],
        };
        expect(start('Halogen/Dashboard', { dashboard })).toEqual([
            'DateTimePicker',
            'chart',
            'chartDrawing',
            'headerActions',
            'statsOverview',
            'tableWidget',
        ]);
    });

    it('are the figures alone for a dashboard of figures, and nothing without a dashboard', () => {
        const dashboard = { widgets: [{ component: 'StatsOverviewWidget' }], headerActions: [] };
        expect(start('Halogen/Dashboard', { dashboard })).toEqual(['statsOverview']);
        expect(start('Halogen/Dashboard', {})).toEqual([]);
    });

    it("are a schema page's table, and the widgets around a page", () => {
        const page = { form: form(), submit: true };
        expect(start('Halogen/Pages/Show', { ...frame, page, table: {} })).toEqual(['tableWidget']);
        expect(start('Halogen/Pages/Show', { ...frame, page, footerWidgets: [{ component: 'ChartWidget' }] })).toEqual([
            'chart',
            'chartDrawing',
        ]);
    });

    it("are the profile's own sections, of those that it has", () => {
        const page = { form: form(), submit: true };
        expect(start('Halogen/Pages/Show', { ...frame, page, isProfile: true })).toEqual([]);
        const sections = { devices: {}, discussionMail: {}, multiFactorAuthentication: {}, accountDeletion: {} };
        expect(start('Halogen/Pages/Show', { ...frame, page, isProfile: true, ...sections })).toEqual(
            Object.keys(sections).sort(),
        );
    });

    it("are a record page's managers, only when it has some", () => {
        const resource = { form: form(field('Select')) };
        const props = { ...frame, resource, relationManagers: [{ name: 'posts' }] };
        expect(start('Halogen/Resources/Edit', props)).toEqual(['Select', 'relationManager', 'relationManagers']);
        expect(start('Halogen/Resources/Edit', { ...props, relationManagers: [] })).toEqual(['Select']);
    });

    it("are a record's neighbours on a page that a list led to", () => {
        const props = { ...frame, resource: { form: form() }, relationManagers: [] };
        for (const page of ['Edit', 'View']) {
            const component = `Halogen/Resources/${page}`;
            expect(start(component, props, '/admin/comments/7?list=')).toEqual(['recordNeighbours']);
            expect(start(component, props, '/admin/comments/7')).toEqual([]);
            const without = { ...props, resource: { form: form(), withoutRecordNavigation: true } };
            expect(start(component, without, '/admin/comments/7?list=')).toEqual([]);
        }
    });

    it("are a simple list's modal, once its URL opens it", () => {
        const resource = { form: form(field('Select')), table: { columns: [] } };
        expect(start('Halogen/Resources/Index', { ...frame, resource })).toEqual([]);
        expect(start('Halogen/Resources/Index', { ...frame, resource, recordModal: {} })).toEqual([
            'Select',
            'recordModal',
        ]);
    });

    it("leave out the chart beside a list's counts while it is folded, and keep another's", () => {
        const tab = { name: 'all', label: 'All', badgeCount: true };
        const resource = { form: form(), table: { columns: [], tabs: [tab, { ...tab, name: 'due' }] } };
        const chart = { name: 'week', component: 'ChartWidget' };
        const props = { ...frame, resource, headerWidgets: [chart] };
        expect(start('Halogen/Resources/Index', props)).toEqual(['chart', 'chartDrawing']);
        expect(start('Halogen/Resources/Index', props, '/admin', true)).toEqual([]);
        const both = { ...props, footerWidgets: [{ ...chart, name: 'month' }] };
        expect(start('Halogen/Resources/Index', both, '/admin', true)).toEqual(['chart', 'chartDrawing']);
    });

    it("are the library of a list's calendar or planner, and of a widget that is one", () => {
        const resource = { form: form(), table: { columns: [] } };
        const index = (layout: string) => start('Halogen/Resources/Index', { ...frame, resource, query: { layout } });
        expect(index('calendar')).toEqual(['tableCalendar']);
        expect(index('planner')).toEqual(['tablePlanner']);
        expect(index('board')).toEqual([]);
        const widget = (component: string) =>
            start('Halogen/Dashboard', { dashboard: { widgets: [{ component }], headerActions: [] } });
        expect(widget('CalendarWidget')).toEqual(['tableCalendar', 'tableWidget']);
        expect(widget('PlannerWidget')).toEqual(['tablePlanner', 'tableWidget']);
    });

    it('are the phone numbers that a list shows', () => {
        const columns = [{ component: 'TextColumn', name: 'phone', phone: 'international' }];
        const resource = { form: form(), table: { columns } };
        expect(start('Halogen/Resources/Index', { ...frame, resource })).toEqual(['phoneNumber']);
    });

    it("are the content locales' switcher of a form, a list or an infolist that names them", () => {
        const locales = { active: 'en', available: [{ code: 'en', label: 'English' }] };
        const translated = form(field('TextInput'));
        expect(start('Halogen/Resources/Create', { resource: { form: { ...translated, locales } } })).toEqual([
            'TextInput',
            'localeSwitcher',
        ]);
        expect(start('Halogen/Resources/Create', { resource: { form: translated } })).toEqual(['TextInput']);
        const props = { ...frame, relationManagers: [] };
        expect(
            start('Halogen/Resources/Index', {
                ...props,
                resource: { form: translated, table: { columns: [], locales } },
            }),
        ).toEqual(['localeSwitcher']);
        const infolist = { components: [], locales };
        expect(start('Halogen/Resources/View', { ...props, resource: { form: translated, infolist } })).toEqual([
            'infolistLocaleSwitcher',
        ]);
    });

    it("are the form's switcher for an infolist, without a chunk of its own for it", () => {
        const localeSwitcher = vi.fn(async () => {});
        const infolist = { components: [], locales: {} };
        const props = { ...frame, resource: { infolist }, relationManagers: [] };
        pageStarter({ localeSwitcher } as never, {}, () => false).startChunks({
            component: 'Halogen/Resources/View',
            url: '/admin',
            props,
        });
        expect(localeSwitcher).toHaveBeenCalledOnce();
    });

    it("are none for a host's page", () => {
        expect(start('CalendarPage', { form: form(field('Select')) })).toEqual([]);
    });

    it("are a record's modal and its form's controls", () => {
        const started: string[] = [];
        starter(started).startRecordModal(form(field('Select')), 'edit');
        expect(started).toEqual(['recordModal', 'Select']);
    });
});

describe("a form's parts", () => {
    it("hold a builder's blocks, and the values' part in place of the controls on a View page", () => {
        const builder = field('Builder', { blocks: [{ name: 'quote', children: [field('RichEditor')] }] });
        expect(startForm([builder], 'create')).toEqual(['Builder', 'RichEditor']);
        const shown = [field('Section', { children: [field('Select')] }), field('TextEntry'), field('Callout')];
        expect(startForm(shown, 'view')).toEqual(['Section', 'value', 'entry', 'Callout']);
        expect(startForm([field('HostField')], 'view')).toEqual([]);
    });

    it('settle once every import has, a failed one included, and skip a control without a chunk', async () => {
        const chunks = { Select: () => Promise.reject(new Error('offline')) };
        await expect(startControls(chunks, [field('Select'), field('TextInput')], 'edit')).resolves.toBeDefined();
    });
});
