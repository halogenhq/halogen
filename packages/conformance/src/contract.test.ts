import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { Ajv2020, type ErrorObject } from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { describe, expect, it } from 'vitest';
import type { CorpusCase } from './case.gen';

// Ajv compiles every file of `contract/v1` and the corpus's case schema in strict mode, offline, each added under its
// file's URL so that their relative references resolve.

const contract = join(import.meta.dirname, '../../../contract/v1');
const corpus = join(import.meta.dirname, '../../../conformance/corpus');
const presence = join(import.meta.dirname, '../../../conformance/contract/v1');
const devMcp = join(import.meta.dirname, '../../../conformance/dev-mcp');
const assistant = join(import.meta.dirname, '../../../conformance/assistant');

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
    return (errors ?? []).map(({ instancePath, message, params, schemaPath }) => {
        const property: string | undefined = params.additionalProperty ?? params.unevaluatedProperty;
        return `${instancePath || '/'} ${message}${property ? `: '${property}'` : ''} (${schemaPath})`;
    });
}

// `ref` is a contract file's definition, such as `schema.schema.json#/$defs/Form`, or the case schema's URL.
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

    type Union = { oneOf: { allOf: [{ properties: { component: { const: string } } }, unknown] }[] };
    const { $defs } = json(join(contract, 'schema.schema.json')) as {
        $defs: Record<'BuiltinComponent' | 'BuiltinColumn' | 'BuiltinFilter', Union> &
            Record<'BuiltinComponentName' | 'BuiltinColumnName' | 'BuiltinFilterName', { enum: string[] }>;
    };
    it.each(['BuiltinComponent', 'BuiltinColumn', 'BuiltinFilter'] as const)(
        // A validator leaves a branch at its tag, before the nested components of its type.
        '%s reserves exactly its union tags, which its branches check first',
        (union) => {
            const tags = $defs[union].oneOf.map((member) => member.allOf[0].properties.component.const);
            expect([...$defs[`${union}Name`].enum].sort()).toEqual(tags.sort());
        },
    );

    const versions = readdirSync(corpus, { withFileTypes: true }).filter((entry) => entry.isDirectory());
    for (const version of versions) {
        const directory = join(corpus, version.name);
        for (const file of readdirSync(directory).filter((name) => name.endsWith('.json'))) {
            const { cases: corpusCases } = json(join(directory, file)) as { cases: CorpusCase[] };
            it.each(corpusCases.map((testCase) => [testCase.name, testCase] as const))(
                `validates ${version.name}/${file}: %s`,
                (_, testCase) => {
                    expect(validate(`${caseSchema}#/$defs/CorpusCase`, testCase)).toEqual([]);
                },
            );
        }
    }
});

// A document of the definition `ref`, and the states of its fields that the contract allows to be absent or `null`.
type PresenceCase = { field: string; state: 'absent' | 'null' | 'value'; value?: unknown };
type PresenceFile = { description: string; ref: string; document: Record<string, unknown>; cases: PresenceCase[] };

function presenceDocument(document: Record<string, unknown>, testCase: PresenceCase): Record<string, unknown> {
    const { [testCase.field]: _, ...rest } = document;
    if (testCase.state === 'absent') return rest;
    return { ...rest, [testCase.field]: testCase.state === 'null' ? null : testCase.value };
}

describe('the broadcast channels', () => {
    it.each([
        ['halogen-user.1', true],
        ['halogen-user.customer.1', true],
        ['halogen-user.', false],
        ['halogen-user.shop.customer.1', false],
    ])('%s is a channel of the contract: %s', (channel, isValid) => {
        expect(validate('broadcast.schema.json#/$defs/BroadcastChannel', channel).length === 0).toBe(isValid);
    });
});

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

    // An icon set's drawings keep the same rules, which each backend's boot checks.
    it("draw lucide's icons with the shapes and attributes of `IconElement`", () => {
        const lucide = join(import.meta.dirname, '../../../node_modules/lucide-static/icon-nodes.json');
        expect(validate('icons.schema.json#/$defs/IconNodes', json(lucide))).toEqual([]);
    });

    // Each backend finds the icons that a value names, whose drawings it sends, by these names.
    it('sit in a property named `icon` or `..Icon`, or in a map named `icons`', () => {
        type Node = { $ref?: string; properties?: Record<string, Node>; additionalProperties?: Node } & object;
        const misnamed: string[] = [];
        const visit = (node: unknown, name: string): void => {
            if (!node || typeof node !== 'object') return;
            const { $ref, properties = {}, additionalProperties, ...rest } = node as Node;
            if ($ref?.endsWith('#/$defs/Icon') && !/^(icon|.+Icon|icons\[\])$/.test(name)) misnamed.push(name);
            for (const [property, value] of Object.entries(properties)) visit(value, property);
            visit(additionalProperties, `${name}[]`);
            // A map's keys, such as the icons of `IconNodes`, name no icon of a value, and the endpoint that answers
            // `IconOptions` sends the drawings of its own list.
            for (const [key, value] of Object.entries(rest)) {
                if (key !== 'propertyNames' && key !== 'IconOptions') visit(value, name);
            }
        };
        for (const file of files) visit(json(join(contract, file)), file);
        expect(misnamed).toEqual([]);
    });
});

describe("the development server's data", () => {
    const { tools } = json(join(devMcp, 'server.json')) as {
        tools: { name: string; inputSchema: object; outputSchema: object }[];
    };
    const { cases } = json(join(devMcp, 'cases.json')) as { cases: { tool: string }[] };

    it.each(tools)('$name says what it takes and answers in JSON Schema', ({ inputSchema, outputSchema }) => {
        expect(ajv.validateSchema(inputSchema)).toBe(true);
        expect(ajv.validateSchema(outputSchema)).toBe(true);
    });

    it('holds cases of the format that calls each tool', () => {
        const isCases = ajv.compile(json(join(devMcp, 'cases.schema.json')) as object);
        expect(isCases(json(join(devMcp, 'cases.json'))) ? [] : problems(isCases.errors)).toEqual([]);
        expect([...new Set(cases.map(({ tool }) => tool))].sort()).toEqual(tools.map(({ name }) => name).sort());
    });
});

describe("the assistant's cases", () => {
    const streams = join(assistant, 'streams');
    const streamCase = pathToFileURL(join(streams, 'case.schema.json')).href;
    ajv.addSchema(json(join(streams, 'case.schema.json')) as object, streamCase);
    const cases = readdirSync(streams).filter((name) => name.endsWith('.json') && name !== 'case.schema.json');

    it.each(cases)('%s is a stream case', (file) => {
        expect(validate(streamCase, json(join(streams, file)))).toEqual([]);
    });

    it('send every chunk of the contract', () => {
        type Chunks = { MessageChunk: { oneOf: { $ref: string }[] } } & Record<
            string,
            { properties: { type: { const: string } } }
        >;
        const { $defs } = json(join(contract, 'assistant.schema.json')) as { $defs: Chunks };
        const types = $defs.MessageChunk.oneOf.map(
            ({ $ref }) => $defs[$ref.slice('#/$defs/'.length)].properties.type.const,
        );
        const sent = cases.flatMap((file) => (json(join(streams, file)) as { chunks: { type: string }[] }).chunks);
        expect([...new Set(sent.map(({ type }) => type))].sort()).toEqual(types.sort());
    });

    it('hold a script of the format that the scripted provider reads', () => {
        const isScript = ajv.compile(json(join(assistant, 'script.schema.json')) as object);
        expect(isScript(json(join(assistant, 'script.json'))) ? [] : problems(isScript.errors)).toEqual([]);
    });
});
