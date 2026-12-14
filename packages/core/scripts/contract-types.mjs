import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { compile } from 'json-schema-to-typescript';

const contract = '../../contract/v1';

// json2ts copies a referenced schema for each description beside its $ref. Keep the description
// on the property and use the type name emitted when compiling the referenced file.
function forTypes(key, value) {
    if (key === 'not') return undefined;
    if (!value?.$ref) return value;
    const { $ref, description } = value;
    if (!$ref.startsWith('#')) return { description, tsType: $ref.split('/').at(-1) };
    return description ? { description, allOf: [{ $ref }] } : value;
}

const types = [];
for (const file of readdirSync(contract).sort()) {
    if (!file.endsWith('.schema.json')) continue;
    const schema = JSON.parse(readFileSync(join(contract, file), 'utf8'), forTypes);
    // Only `not` uses these enums. TypeScript cannot exclude literal names from string.
    delete schema.$defs.BuiltinComponentName;
    delete schema.$defs.BuiltinColumnName;
    delete schema.$defs.BuiltinFilterName;
    types.push(
        await compile(schema, file, {
            unreachableDefinitions: true,
            declareExternallyReferenced: false,
            additionalProperties: false,
            bannerComment: '',
            style: { singleQuote: true, tabWidth: 4, printWidth: 120 },
        }),
    );
}
writeFileSync('src/contract.gen.ts', types.join(''));
