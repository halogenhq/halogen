import type { Form } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';

export type FormQueryFilter = FilterOf<'QueryFilter'> & { form: Form };
