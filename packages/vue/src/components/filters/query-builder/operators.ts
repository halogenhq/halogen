import type { MessageKey, QueryConstraint } from '@halogenhq/core';

// Each operator's words, and its inverse's, which a relationship's "is filled" says as "has any" and "has none".
const OPERATORS: Record<string, MessageKey> = {
    contains: 'table.filters.query_builder.contains',
    'contains.inverse': 'table.filters.query_builder.contains_inverse',
    starts_with: 'table.filters.query_builder.starts_with',
    'starts_with.inverse': 'table.filters.query_builder.starts_with_inverse',
    ends_with: 'table.filters.query_builder.ends_with',
    'ends_with.inverse': 'table.filters.query_builder.ends_with_inverse',
    equals: 'table.filters.query_builder.equals',
    'equals.inverse': 'table.filters.query_builder.equals_inverse',
    is_min: 'table.filters.query_builder.is_min',
    'is_min.inverse': 'table.filters.query_builder.is_min_inverse',
    is_max: 'table.filters.query_builder.is_max',
    'is_max.inverse': 'table.filters.query_builder.is_max_inverse',
    is_after: 'table.filters.query_builder.is_after',
    'is_after.inverse': 'table.filters.query_builder.is_after_inverse',
    is_before: 'table.filters.query_builder.is_before',
    'is_before.inverse': 'table.filters.query_builder.is_before_inverse',
    is_date: 'table.filters.query_builder.is_date',
    'is_date.inverse': 'table.filters.query_builder.is_date_inverse',
    is_month: 'table.filters.query_builder.is_month',
    'is_month.inverse': 'table.filters.query_builder.is_month_inverse',
    is_year: 'table.filters.query_builder.is_year',
    'is_year.inverse': 'table.filters.query_builder.is_year_inverse',
    is_true: 'table.filters.query_builder.is_true',
    'is_true.inverse': 'table.filters.query_builder.is_true_inverse',
    is: 'table.filters.query_builder.is',
    'is.inverse': 'table.filters.query_builder.is_inverse',
    is_filled: 'table.filters.query_builder.is_filled',
    'is_filled.inverse': 'table.filters.query_builder.is_filled_inverse',
};

const RELATIONSHIP_OPERATORS: Record<string, MessageKey> = {
    is_filled: 'table.filters.query_builder.has',
    'is_filled.inverse': 'table.filters.query_builder.has_inverse',
};

export function operatorWords(constraint: QueryConstraint): Record<string, MessageKey> {
    return constraint.kind === 'relationship' ? { ...OPERATORS, ...RELATIONSHIP_OPERATORS } : OPERATORS;
}
