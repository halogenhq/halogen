import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { Ajv2020, type ErrorObject } from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { describe, expect, it } from 'vitest';
import type { CorpusCase } from './case.gen';

/**
 * The contract's suite in TypeScript (D62): Ajv compiles every file of `contract/v1` in strict mode, offline, and the
 * corpus's case schema beside them, each added under its file's URL so that their relative references resolve between
 * them, and validates every case of the schema corpus and every presence case against them.
 */

const contract = join(import.meta.dirname, '../../../contract/v1');
const corpus = join(import.meta.dirname, '../../../conformance/corpus');
const presence = join(import.meta.dirname, '../../../conformance/contract/v1');

const ajv = new Ajv2020({ strict: true, allowUnionTypes: true, allErrors: true });
addFormats(ajv);
// json-schema-to-typescript's annotation of a part's TypeScript type, which validates nothing.
ajv.addVocabulary(['tsType']);
const files = readdirSync(contract).filter((name) => name.endsWith('.schema.json'));
const json = (path: string): unknown => JSON.parse(readFileSync(path, 'utf8'));
for (const file of files) ajv.addSchema(json(join(contract, file)) as object, pathToFileURL(join(contract, file)).href);
const caseSchema = pathToFileURL(join(corpus, 'case.schema.json')).href;
ajv.addSchema(json(join(corpus, 'case.schema.json')) as object, caseSchema);

function problems(errors: ErrorObject[] | null | undefined): string[] {
    return (errors ?? []).map((error) => `${error.instancePath || '/'} ${error.message} (${error.schemaPath})`);
}

/**
 * The errors of `value` against the definition at `ref`, a contract file's, such as `schema.schema.json#/$defs/Form`,
 * or the case schema's, as its URL gives it.
 */
function validate(ref: string, value: unknown): string[] {
    const validator = ajv.getSchema(new URL(ref, pathToFileURL(`${contract}/`)).href);
    if (!validator) throw new Error(`no schema has ${ref}`);
    return validator(value) ? [] : problems(validator.errors);
}

describe('the contract', () => {
    it('compiles every file and the case schema in strict mode', () => {
        expect(files.length).toBeGreaterThan(0);
        for (const file of [...files, caseSchema]) {
            expect(ajv.getSchema(new URL(file, pathToFileURL(`${contract}/`)).href), file).toBeTypeOf('function');
        }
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
            const { cases: corpusCases } = json(join(directory, file)) as { cases: CorpusCase[] };
            if (version.name === 'v1') {
                for (const testCase of corpusCases) {
                    for (const filter of 'resource' in testCase ? testCase.resource.table.filters : []) {
                        if (!filter.custom) filterTags.add(filter.component);
                    }
                }
            }
            it.each(corpusCases.map((testCase) => [testCase.name, testCase] as const))(
                `validates ${version.name}/${file}: %s`,
                (_, testCase) => {
                    expect(validate(`${caseSchema}#/$defs/CorpusCase`, testCase)).toEqual([]);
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

// The contract's icons are a lucide release; Rust's and Go's lists are tested against the contract alone.
describe('icons', () => {
    it("list the icons of lucide-static's release", () => {
        const lucide = join(import.meta.dirname, '../../../node_modules/lucide-static');
        const icons = json(join(contract, 'icons.schema.json')) as {
            $defs: { LucideIcon: { enum: string[] }; LucideVersion: { const: string } };
        };
        const { version } = json(join(lucide, 'package.json')) as { version: string };
        const released = Object.keys(json(join(lucide, 'icon-nodes.json')) as object).sort();
        expect(icons.$defs.LucideVersion.const).toBe(version);
        expect(icons.$defs.LucideIcon.enum).toEqual(released);
    });
});
