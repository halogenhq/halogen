import type { Component } from '@halogenhq/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { chunks as controls } from '@/components/form/form-chunks';
import { chunks as parts, startChunks } from '@/lib/page-chunks';

const narrow = vi.hoisted(() => ({ value: false as boolean | undefined }));
vi.mock('@/lib/use-breakpoint', () => ({ isBelow: () => narrow.value }));

// The chunks that a call starts, by their maps' names.
let started: string[];

beforeEach(() => {
    started = [];
    for (const map of [parts, controls] as Record<string, () => Promise<unknown>>[]) {
        for (const name of Object.keys(map)) {
            vi.spyOn(map, name).mockImplementation(async () => started.push(name));
        }
    }
});

afterEach(() => {
    vi.restoreAllMocks();
});

const field = (component: string, extra: object = {}) => ({ component, name: component, ...extra }) as Component;
const form = (...components: Component[]) => ({ components });
const frame = { headerWidgets: [], footerWidgets: [] };

function start(component: string, props: object, url = '/admin') {
    started.length = 0;
    startChunks({ component, url, props });
    return [...started].sort();
}

describe("a page's chunks", () => {
    it("start with a form's controls, nested ones included, and leave out those that its schema doesn't draw", () => {
        const schema = form(field('TextInput'), field('Tabs', { children: [field('Select')] }));
        expect(start('Halogen/Resources/Create', { resource: { form: schema } })).toEqual(['Select', 'Tabs']);
    });

    it("start with an auth page's controls", () => {
        expect(start('Halogen/Auth/Register', { form: form(field('Select')) })).toEqual(['Select']);
    });

    it("start with a dashboard's figures, charts, tables, filters' controls and header actions", () => {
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

    it('start with the figures alone for a dashboard of figures, and nothing without a dashboard', () => {
        const dashboard = { widgets: [{ component: 'StatsOverviewWidget' }], headerActions: [] };
        expect(start('Halogen/Dashboard', { dashboard })).toEqual(['statsOverview']);
        expect(start('Halogen/Dashboard', {})).toEqual([]);
    });

    it("start with a schema page's table, and the widgets around a page", () => {
        const page = { form: form(), submit: true };
        expect(start('Halogen/Pages/Show', { ...frame, page, table: {} })).toEqual(['tableWidget']);
        expect(start('Halogen/Pages/Show', { ...frame, page, footerWidgets: [{ component: 'ChartWidget' }] })).toEqual([
            'chart',
            'chartDrawing',
        ]);
    });

    it("start with a record page's managers, only when it has some", () => {
        const resource = { form: form(field('Select')) };
        const props = { ...frame, resource, relationManagers: [{ name: 'posts' }] };
        expect(start('Halogen/Resources/Edit', props)).toEqual(['Select', 'relationManager', 'relationManagers']);
        expect(start('Halogen/Resources/Edit', { ...props, relationManagers: [] })).toEqual(['Select']);
    });

    it("start with a record's neighbours on a page that a list led to", () => {
        const props = { ...frame, resource: { form: form() }, relationManagers: [] };
        for (const page of ['Edit', 'View']) {
            const component = `Halogen/Resources/${page}`;
            expect(start(component, props, '/admin/comments/7?list=')).toEqual(['recordNeighbours']);
            expect(start(component, props, '/admin/comments/7')).toEqual([]);
            const without = { ...props, resource: { form: form(), withoutRecordNavigation: true } };
            expect(start(component, without, '/admin/comments/7?list=')).toEqual([]);
        }
    });

    it("start with a simple list's modal, once its URL opens it", () => {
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
        narrow.value = true;
        expect(start('Halogen/Resources/Index', props)).toEqual([]);
        expect(start('Halogen/Resources/Index', { ...props, footerWidgets: [{ ...chart, name: 'month' }] })).toEqual([
            'chart',
            'chartDrawing',
        ]);
        // WebKit runs the bundle before the theme's stylesheet has given the breakpoint its width.
        narrow.value = undefined;
        expect(start('Halogen/Resources/Index', props)).toEqual([]);
        narrow.value = false;
    });

    it('start with the phone numbers that a list shows', () => {
        const columns = [{ component: 'TextColumn', name: 'phone', phone: 'international' }];
        const resource = { form: form(), table: { columns } };
        expect(start('Halogen/Resources/Index', { ...frame, resource })).toEqual(['phoneNumber']);
    });

    it("start with the content locales' switcher of a form, a list or an infolist that names them", () => {
        const locales = { active: 'en', available: [{ code: 'en', label: 'English' }] };
        const translated = form(field('TextInput'));
        expect(start('Halogen/Resources/Create', { resource: { form: { ...translated, locales } } })).toEqual([
            'localeSwitcher',
        ]);
        expect(start('Halogen/Resources/Create', { resource: { form: translated } })).toEqual([]);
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

    it("start nothing for a host's page", () => {
        expect(start('CalendarPage', { form: form(field('Select')) })).toEqual([]);
    });
});
