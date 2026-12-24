import type { BuilderBlock } from '@halogenhq/core';

type BlockGroup = { heading?: string; blocks: BuilderBlock[] };

// In the order that the groups first come, the types of no group first.
export function blockGroups(blocks: BuilderBlock[]): BlockGroup[] {
    const groups: BlockGroup[] = [{ blocks: [] }];
    for (const block of blocks) {
        const heading = block.group ?? undefined;
        let group = groups.find((candidate) => candidate.heading === heading);
        if (!group) {
            group = { heading, blocks: [] };
            groups.push(group);
        }
        group.blocks.push(block);
    }
    return groups.filter((group) => group.blocks.length > 0);
}
