import type { Proposal } from '@halogenhq/core';

// Whether its summary already names its one record, as `Publish “Rust in production”`.
export function namesItsRecord(proposal: Proposal): boolean {
    return proposal.records.length === 1 && (proposal.count ?? 1) === 1;
}
