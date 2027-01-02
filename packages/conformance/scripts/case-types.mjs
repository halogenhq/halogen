import { readFileSync, writeFileSync } from 'node:fs';
import { compile } from 'json-schema-to-typescript';

// A reference to the contract is core's type of the same part, which its `tsType` names: only validation follows the
// reference, since json2ts would name the part after the reference's last segment where it is an object.
function forTypes(key, value) {
    if (!value?.$ref || value.$ref.startsWith('#')) return value;
    const { $ref: _, ...type } = value;
    return type;
}

const schema = JSON.parse(readFileSync('../../conformance/corpus/case.schema.json', 'utf8'), forTypes);
const types = await compile(schema, 'case.schema', {
    unreachableDefinitions: true,
    declareExternallyReferenced: false,
    additionalProperties: false,
    bannerComment: `import type {
    ActionItem,
    AiAccessState,
    BoardColumnRecords,
    ColumnSummaries,
    Dashboard,
    FileDetailsByPath,
    FileUrls,
    FilterIndicator,
    Form,
    Infolist,
    LiveEndpoint,
    MessageKey,
    Notification,
    Operation,
    OptionLabels,
    PageComponent,
    Paginator,
    PlannerRow,
    RecordActionState,
    RecordGroup,
    RecordParents,
    RenderHook,
    RenderHookComponent,
    Resource,
    ResourceRecord,
    ResourcesIndexProps,
    SavedViews,
    TableQuery,
    ValidationErrors,
    Widget,
    Width
} from '@halogenhq/core';`,
    style: { singleQuote: true, tabWidth: 4, printWidth: 120 },
});
writeFileSync('src/case.gen.ts', types);
