// @vitest-environment jsdom
import {
    translator,
    type ActionsEndpoint,
    type BulkActionNames,
    type Form,
    type Infolist,
    type MessageKey,
    type Operation,
    type OptionLabels,
    type RecordAbilities,
    type RecordActionState,
    type RecordActionStates,
    type Resource,
    type ResourceRecord,
    type SharedProps,
    type TableQuery,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, type ByRoleMatcher } from '@testing-library/react';
import axe from 'axe-core';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useFormStore } from '@/lib/form-store';
import translations from '../../../crates/halogen/resources/lang/en.json';
import { actionsOf } from '@/components/actions/action-group-menu';
import { DataTable } from '@/components/data-table';
import { FormRenderer } from '@/components/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { RelationManagerTable, managerProp } from '@/components/relation-managers/relation-manager-table';

/*
 * The schema corpus (D31): what the builders produce for every built-in component, layout, column, filter and action,
 * in each of its states, which `crates/halogen/tests/corpus.rs` generates into
 * `crates/halogen-schema/fixtures/components/v{VERSION}`. Every version's corpus renders here, so the renderer keeps
 * rendering schema N-1: a case fails when a component renders as unknown, when anything logs an error, when axe finds
 * a WCAG 2.2 A or AA violation, or when the page doesn't show what the case expects, as a renamed key does.
 */

/**
 * A name in the panel's own words, such as a built-in action's: the key of its message, which hosts translate by that
 * key, so that a frozen corpus doesn't hold the renderer's wording.
 */
type Message = { message: MessageKey; replace?: Record<string, string> };

/** What a case expects the page to show, as Testing Library queries it: an element of a role, with its name or not. */
type Query = { role: ByRoleMatcher; name?: string | Message } | { label: string } | { text: string };

type RoleQuery = Extract<Query, { role: ByRoleMatcher }>;

type Case = {
    name: string;
    expect: Query[];
    /**
     * What to click before the expectations, the first element each query finds, in turn: an action's trigger, or a
     * row's menu and then its item.
     */
    click?: RoleQuery | RoleQuery[];
    /**
     * The page's props beside the schema, such as the entries' URLs, the errors of a failed save and what the form's
     * actions that run on the server are for the user.
     */
    props?: {
        entryUrls?: Record<string, string>;
        optionLabels?: OptionLabels;
        errors?: Record<string, string>;
        formActions?: Record<string, RecordActionState>;
    };
} & (
    | { form: Form; operation: Operation; record: ResourceRecord }
    | { infolist: Infolist; record: ResourceRecord }
    | { resource: Resource; records: ResourceRecord[] }
);

type Corpus = { description: string; cases: Case[] };

const root = join(import.meta.dirname, '../../../crates/halogen-schema/fixtures/components');

const t = translator({ panel: { locale: 'en' } as SharedProps['panel'], translations });

const versions = readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && /^v\d+$/.test(entry.name))
    .map((entry) => entry.name);

/** The props of the page that every case renders on, which a relation manager's table reads its own from. */
const page: { props: Record<string, unknown> } = { props: {} };

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    WhenVisible: ({ fallback }: { fallback: ReactNode }) => fallback,
}));

const errors: unknown[][] = [];

beforeEach(() => {
    page.props = {
        panel: { path: '/admin', locale: 'en', brandName: 'The Forge' },
        auth: { user: null },
        translations,
    };
    errors.length = 0;
    vi.spyOn(console, 'error').mockImplementation((...args) => void errors.push(args));
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

it('holds a corpus of the current schema version', () => {
    expect(versions.length).toBeGreaterThan(0);
});

for (const version of versions) {
    const directory = join(root, version);
    for (const file of readdirSync(directory).filter((name) => name.endsWith('.json'))) {
        const corpus = JSON.parse(readFileSync(join(directory, file), 'utf8')) as Corpus;
        describe(`${version}/${file}`, () => {
            it.each(corpus.cases.map((testCase) => [testCase.name, testCase] as const))(
                '%s',
                async (_, testCase) => {
                    await act(async () => {
                        render(<Page testCase={testCase} />);
                    });
                    for (const click of [testCase.click ?? []].flat()) {
                        const [trigger] = await find(click);
                        await act(async () => {
                            fireEvent.click(trigger);
                        });
                    }
                    for (const query of testCase.expect) await find(query);
                    expect(document.body.textContent).not.toContain(translations['forms.unknown_component']);
                    const { violations } = await axe.run(document.body, {
                        runOnly: {
                            type: 'tag',
                            values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'],
                        },
                        // jsdom lays nothing out, so axe can't measure contrast; the E2E audits measure it.
                        rules: { 'color-contrast': { enabled: false } },
                    });
                    expect(
                        violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`),
                    ).toEqual([]);
                    expect(errors).toEqual([]);
                },
                20_000,
            );
        });
    }
}

/** The elements that `query` finds, once the lazy chunks they need, such as a modal's or an editor's, have loaded. */
function find(query: Query) {
    const wait = { timeout: 5000 };
    if ('role' in query) {
        const { name } = query;
        return screen.findAllByRole(
            query.role,
            { name: typeof name === 'object' ? t(name.message, name.replace) : name },
            wait,
        );
    }
    if ('label' in query) return screen.findAllByLabelText(query.label, undefined, wait);
    return screen.findAllByText(query.text, undefined, wait);
}

function Page({ testCase }: { testCase: Case }) {
    if ('form' in testCase) return <FormPage testCase={testCase} />;
    if ('infolist' in testCase) {
        return (
            <InfolistRenderer
                infolist={testCase.infolist}
                record={testCase.record}
                entryUrls={testCase.props?.entryUrls ?? {}}
            />
        );
    }
    return <ListPage resource={testCase.resource} records={testCase.records} />;
}

function FormPage({ testCase }: { testCase: Extract<Case, { form: Form }> }) {
    const { form, operation, record } = testCase;
    const actions: ActionsEndpoint = {
        url: '/admin/posts/form-actions',
        action: 'create',
        states: testCase.props?.formActions ?? {},
    };
    const store = useFormStore(
        form.components,
        operation,
        operation === 'create' ? undefined : record,
        undefined,
        undefined,
        actions,
    );
    const errors = testCase.props?.errors;
    return (
        <FormRenderer
            store={errors ? { ...store, errors: { ...store.errors, ...errors } } : store}
            resourceUrl="/admin/posts"
            columns={form.columns}
            optionLabels={testCase.props?.optionLabels}
            entryUrls={testCase.props?.entryUrls}
            recordKey={operation === 'create' ? undefined : '1'}
            files={{ resource: 'posts' }}
        />
    );
}

/**
 * The list page of `resource` over `records`, each of which allows everything: every ability, every record action and
 * every bulk action, and the user may run each of the toolbar's actions that run on no record. A table with header actions is a relation manager's, which its owner's page shows.
 */
function ListPage({ resource, records }: { resource: Resource; records: ResourceRecord[] }) {
    const key = (record: ResourceRecord) => String(record[resource.recordRouteKeyName]);
    const each = <T,>(value: (record: ResourceRecord) => T) =>
        Object.fromEntries(records.map((record) => [key(record), value(record)]));
    const can: RecordAbilities = each(() => ['view', 'update', 'delete']);
    const recordActions: RecordActionStates = each(() =>
        Object.fromEntries(actionsOf(resource.table.recordActions).map((action) => [action.name, {}])),
    );
    const bulkActions: BulkActionNames = each(() =>
        actionsOf(resource.table.toolbarActions)
            .filter((action) => !action.isResourceAction)
            .map((action) => action.name),
    );
    const toolbarStates = Object.fromEntries(
        actionsOf(resource.table.toolbarActions)
            .filter((action) => action.isResourceAction)
            .map((action) => [action.name, {}]),
    );
    const query: TableQuery = {
        search: null,
        sort: null,
        descending: false,
        page: 1,
        cursor: null,
        perPage: resource.table.defaultPaginationPageOption || 10,
        filters: {},
    };
    const paginator = {
        data: records,
        current_page: 1,
        last_page: 1,
        per_page: query.perPage ?? 10,
        total: records.length,
        from: records.length ? 1 : null,
        to: records.length || null,
        links: [],
    };
    if (resource.table.headerActions.length > 0) {
        page.props[managerProp('posts')] = {
            resource,
            optionLabels: {},
            records: paginator,
            can,
            recordActions,
            query,
        };
        return (
            <RelationManagerTable
                name="posts"
                owner={{ ...resource, slug: 'staff' }}
                record={{ id: 1, name: 'Ada Lovelace' }}
                readOnly={false}
            />
        );
    }
    return (
        <DataTable
            resource={resource}
            records={paginator}
            can={can}
            recordActions={recordActions}
            bulkActions={bulkActions}
            toolbarStates={toolbarStates}
            query={query}
        />
    );
}
