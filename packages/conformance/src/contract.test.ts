import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Ajv2020, type ErrorObject } from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { describe, expect, it } from 'vitest';

/**
 * The contract's suite in TypeScript (D62): Ajv compiles every file of `contract/v1` in strict mode, offline, each
 * added under its file name so that the files' relative references resolve between them, and validates every case of
 * the schema corpus and every presence case against it.
 */

const contract = join(import.meta.dirname, '../../../contract/v1');
const corpus = join(import.meta.dirname, '../../../conformance/corpus');
const presence = join(import.meta.dirname, '../../../conformance/contract/v1');

const ajv = new Ajv2020({ strict: true, allowUnionTypes: true, allErrors: true });
addFormats(ajv);
// json-schema-to-typescript's annotation of a pattern's TypeScript, which validates nothing.
ajv.addVocabulary(['tsType']);
const files = readdirSync(contract).filter((name) => name.endsWith('.schema.json'));
for (const file of files) ajv.addSchema(JSON.parse(readFileSync(join(contract, file), 'utf8')), file);

const json = (path: string): unknown => JSON.parse(readFileSync(path, 'utf8'));

function problems(errors: ErrorObject[] | null | undefined): string[] {
    return (errors ?? []).map((error) => `${error.instancePath || '/'} ${error.message} (${error.schemaPath})`);
}

/** The errors of `value` against the contract's definition at `ref`, such as `schema.schema.json#/$defs/Form`. */
function validate(ref: string, value: unknown): string[] {
    const validator = ajv.getSchema(ref);
    if (!validator) throw new Error(`the contract has no ${ref}`);
    return validator(value) ? [] : problems(validator.errors);
}

/**
 * What each part of a corpus case is on the wire: the form, infolist, resource, dashboard and widgets that a page's
 * schema carries, the record and records it shows, and the page's props beside them, each a prop of the resource pages.
 */
const parts: Record<string, string> = {
    form: 'schema.schema.json#/$defs/Form',
    dashboard: 'schema.schema.json#/$defs/Dashboard',
    infolist: 'schema.schema.json#/$defs/Infolist',
    resource: 'schema.schema.json#/$defs/Resource',
    operation: 'schema.schema.json#/$defs/Operation',
    record: 'records.schema.json#/$defs/ResourceRecord',
};

/** The page whose props each of a scene's props is: the list's, the edit page's, the View page's or a schema page's. */
const sceneProps: Record<string, string> = {
    aiAccess: 'PagesShowProps',
    entryUrls: 'ResourcesViewProps',
    optionLabels: 'ResourcesEditProps',
    formActions: 'ResourcesEditProps',
    query: 'ResourcesIndexProps',
    groups: 'ResourcesIndexProps',
    summaries: 'ResourcesIndexProps',
    lazyStates: 'ResourcesIndexProps',
    tabCounts: 'ResourcesIndexProps',
    searchCapped: 'ResourcesIndexProps',
    savedViews: 'ResourcesIndexProps',
};

/**
 * A scene's query as the page's props hold it: a case sets what it shows, such as the sort, over a list's first page
 * with nothing searched, grouped or filtered.
 */
const unqueried = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: 1,
    cursor: null,
    perPage: 10,
    filters: {},
};

const pages = json(join(contract, 'pages.schema.json')) as {
    $defs: Record<string, { allOf: { properties?: Record<string, unknown> }[] }>;
};

/** The reference to the prop `key` among the own props of the page props `page`, the last part of their `allOf`. */
function propRef(page: string, key: string): string {
    const index = pages.$defs[page].allOf.findIndex((part) => part.properties && key in part.properties);
    return `pages.schema.json#/$defs/${page}/allOf/${index}/properties/${key}`;
}

type CorpusCase = Record<string, unknown> & {
    name: string;
    resource?: { table: { filters: { component: string; custom?: string }[] } };
};

function caseProblems(testCase: CorpusCase): string[] {
    const found: string[] = [];
    const check = (path: string, ref: string, value: unknown) =>
        found.push(...validate(ref, value).map((problem) => `${path}${problem}`));
    for (const [key, ref] of Object.entries(parts)) if (key in testCase) check(key, ref, testCase[key]);
    for (const [index, record] of ((testCase.records as unknown[] | undefined) ?? []).entries()) {
        check(`records/${index}`, parts.record, record);
    }
    for (const [index, widget] of ((testCase.widgets as unknown[] | undefined) ?? []).entries()) {
        check(`widgets/${index}`, 'schema.schema.json#/$defs/Widget', widget);
    }
    const props = (testCase.props as Record<string, unknown> | undefined) ?? {};
    for (const [key, value] of Object.entries(props)) {
        const page = sceneProps[key];
        if (key === 'errors') check('props/errors', 'errors.schema.json#/$defs/ValidationErrors', value);
        // A scene's paginator is the page's records without them.
        else if (key === 'paginator')
            check('props/paginator', 'paginator.schema.json#/$defs/Records', { ...(value as object), data: [] });
        else if (key === 'query') check('props/query', propRef(page, key), { ...unqueried, ...(value as object) });
        else if (page) check(`props/${key}`, propRef(page, key), value);
        else found.push(`props/${key} is no prop of a resource's pages`);
    }
    return found;
}

describe('the contract', () => {
    it('compiles every file in strict mode', () => {
        expect(files.length).toBeGreaterThan(0);
        for (const file of files) expect(ajv.getSchema(file), file).toBeTypeOf('function');
    });

    type Union = { oneOf: { allOf: [unknown, { properties: { component: { const: string } } }] }[] };
    const { $defs } = json(join(contract, 'schema.schema.json')) as {
        $defs: Record<'BuiltinComponent' | 'BuiltinColumn', Union> &
            Record<'BuiltinComponentName' | 'BuiltinColumnName' | 'BuiltinFilterName', { enum: string[] }>;
    };
    it.each(['BuiltinComponent', 'BuiltinColumn'] as const)('%s reserves exactly its union tags', (union) => {
        const tags = $defs[union].oneOf.map((member) => member.allOf[1].properties.component.const);
        expect([...$defs[`${union}Name`].enum].sort()).toEqual(tags.sort());
    });

    // Filter is open in v1, so its built-in tags come from the union of the corpus's table filters.
    const filterTags = new Set<string>();
    const versions = readdirSync(corpus, { withFileTypes: true }).filter((entry) => entry.isDirectory());
    for (const version of versions) {
        const directory = join(corpus, version.name);
        for (const file of readdirSync(directory).filter((name) => name.endsWith('.json'))) {
            const { cases } = json(join(directory, file)) as { cases: CorpusCase[] };
            if (version.name === 'v1') {
                for (const { resource } of cases) {
                    for (const filter of resource?.table.filters ?? []) {
                        if (!filter.custom) filterTags.add(filter.component);
                    }
                }
            }
            it.each(cases.map((testCase) => [testCase.name, testCase] as const))(
                `validates ${version.name}/${file}: %s`,
                (_, testCase) => {
                    expect(caseProblems(testCase)).toEqual([]);
                },
            );
        }
    }

    it('reserves exactly the built-in filter tags', () => {
        expect([...$defs.BuiltinFilterName.enum].sort()).toEqual([...filterTags].sort());
    });
});

/**
 * A file of presence cases: a document of the definition `ref`, and the states of its fields that the contract allows
 * to be absent or `null`, each of which is the document with the field left out, set to `null` or set to `value`.
 */
type PresenceCase = { field: string; state: 'absent' | 'null' | 'value'; value?: unknown };
type PresenceFile = { description: string; ref: string; document: Record<string, unknown>; cases: PresenceCase[] };

/** The document of a presence case: the file's document with the case's field in its state. */
function presenceDocument(document: Record<string, unknown>, testCase: PresenceCase): Record<string, unknown> {
    const { [testCase.field]: _, ...rest } = document;
    if (testCase.state === 'absent') return rest;
    return { ...rest, [testCase.field]: testCase.state === 'null' ? null : testCase.value };
}

describe('the presence cases', () => {
    for (const file of readdirSync(presence).filter((name) => name.endsWith('.json'))) {
        const { ref, document, cases } = json(join(presence, file)) as PresenceFile;
        it(`${file} holds each field absent, null and with a value`, () => {
            const fields = [...new Set(cases.map((testCase) => testCase.field))];
            for (const field of fields) {
                const states = cases.filter((testCase) => testCase.field === field).map((testCase) => testCase.state);
                expect([field, states.sort()]).toEqual([field, ['absent', 'null', 'value']]);
            }
            expect(cases.find((testCase) => testCase.state === 'value' && testCase.value == null)).toBeUndefined();
        });
        it.each(cases.map((testCase) => [`${testCase.field} ${testCase.state}`, testCase] as const))(
            `validates ${file}: %s`,
            (_, testCase) => {
                expect(validate(ref, presenceDocument(document, testCase))).toEqual([]);
            },
        );
    }
});
