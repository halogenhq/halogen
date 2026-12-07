import type { ContainerSize } from '@halogenhq/core';

// Every container size, which the record keeps in step with the schema's `ContainerSize`.
const SIZES: Record<ContainerSize, true> = {
    xs: true,
    sm: true,
    md: true,
    lg: true,
    xl: true,
    '2xl': true,
    '3xl': true,
    '4xl': true,
    '5xl': true,
    '6xl': true,
    '7xl': true,
};

/** The keys whose values follow the width of the component's container, by `Responsive` steps. */
const RESPONSIVE = new Set([
    'columns',
    'columnSpan',
    'columnStart',
    'columnOrder',
    'grid',
    'contentGrid',
    'blockPickerColumns',
    'filtersFormColumns',
]);

/** The keys that name the container size from which something shows. */
const FROM = new Set(['visibleFrom', 'labeledFrom']);

function isObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * The problems of the layout that `schema` holds, at `path`: a step that isn't a container size, as a window's
 * breakpoint would be, a form or an infolist of components whose columns aren't set, and a table without the filters' layout, columns
 * and width that the schema sets for every renderer (D57).
 */
export function layoutProblems(schema: unknown, path = '$'): string[] {
    if (Array.isArray(schema)) return schema.flatMap((item, index) => layoutProblems(item, `${path}[${index}]`));
    if (!isObject(schema)) return [];
    const problems: string[] = [];
    for (const [key, value] of Object.entries(schema)) {
        const at = `${path}.${key}`;
        if (RESPONSIVE.has(key) && isObject(value)) {
            for (const size of Object.keys(value)) {
                if (size !== 'default' && !(size in SIZES))
                    problems.push(`${at} steps at "${size}", no container size`);
            }
        }
        // A flex's and a split's `from` is where their parts sit side by side.
        const sizes = FROM.has(key) || (key === 'from' && (schema.component === 'Flex' || schema.type === 'split'));
        if (sizes && typeof value === 'string' && !(value in SIZES)) {
            problems.push(`${at} is "${value}", no container size`);
        }
        problems.push(...layoutProblems(value, at));
    }
    const components = schema.components;
    if ((path.endsWith('.form') || path.endsWith('.infolist')) && Array.isArray(components) && components.length > 0) {
        const columns = schema.columns;
        if (!isObject(columns) || Object.keys(columns).length === 0) problems.push(`${path} has no columns`);
    }
    if (path.endsWith('.table') && Array.isArray(schema.columns)) {
        for (const key of ['filtersLayout', 'filtersFormColumns', 'filtersFormWidth']) {
            if (schema[key] === undefined || schema[key] === null) problems.push(`${path} has no ${key}`);
        }
    }
    return problems;
}
